//! Analysis pipeline: bounded file reads -> syntax parsing -> resolution -> graph.

use std::path::Path;
use std::time::Instant;

use dunce::canonicalize;
use serde::{Deserialize, Serialize};

use super::AnalyzerRegistry;
use crate::error::AppError;
use crate::graph::{DependencyGraph, GraphBuilder, GraphLimits};
use crate::models::ScanResult;
use crate::resolver::Resolver;

pub const DEFAULT_MAX_SOURCE_BYTES: u64 = 1_000_000;
pub const DEFAULT_MAX_FILES: usize = 5_000;
pub const DEFAULT_MAX_EDGES: usize = 100_000;
const HARD_MAX_SOURCE_BYTES: u64 = 10_000_000;
const HARD_MAX_FILES: usize = 50_000;
const HARD_MAX_EDGES: usize = 500_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisOptions {
    /// Files larger than this are reported as failures, never read.
    pub max_source_bytes: u64,
    pub max_files: usize,
    pub max_edges: usize,
    pub include_type_only: bool,
}

impl Default for AnalysisOptions {
    fn default() -> Self {
        Self {
            max_source_bytes: DEFAULT_MAX_SOURCE_BYTES,
            max_files: DEFAULT_MAX_FILES,
            max_edges: DEFAULT_MAX_EDGES,
            include_type_only: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AnalysisLimits {
    pub max_source_bytes: u64,
    pub max_files: usize,
    pub max_edges: usize,
    pub include_type_only: bool,
}

impl AnalysisOptions {
    pub fn sanitized(self) -> AnalysisLimits {
        AnalysisLimits {
            max_source_bytes: self.max_source_bytes.clamp(1, HARD_MAX_SOURCE_BYTES),
            max_files: self.max_files.clamp(1, HARD_MAX_FILES),
            max_edges: self.max_edges.clamp(1, HARD_MAX_EDGES),
            include_type_only: self.include_type_only,
        }
    }
}

pub struct AnalysisEngine {
    registry: AnalyzerRegistry,
}

impl Default for AnalysisEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl AnalysisEngine {
    pub fn new() -> Self {
        Self { registry: AnalyzerRegistry::new() }
    }

    /// Analyse the files in an existing scan result. Re-uses the scanner's
    /// exclusions and normalized paths; performs no writes and no execution.
    pub fn analyze(
        &self,
        root: &Path,
        scan: &ScanResult,
        options: &AnalysisOptions,
    ) -> Result<DependencyGraph, AppError> {
        let started = Instant::now();
        let limits = options.clone().sanitized();

        let canonical_root = canonicalize(root)
            .map_err(|_| AppError::NotFound(root.to_string_lossy().into_owned()))?;
        if !canonical_root.is_dir() {
            return Err(AppError::NotADirectory(
                canonical_root.to_string_lossy().into_owned(),
            ));
        }

        let tsconfig_source = scan
            .files
            .iter()
            .find(|file| file.path == "tsconfig.json")
            .and_then(|file| read_source(&canonical_root, &file.path, limits.max_source_bytes).ok());

        let resolver = Resolver::new(&scan.files, tsconfig_source.as_deref());
        let mut builder = GraphBuilder::new(
            canonical_root.to_string_lossy().into_owned(),
            GraphLimits { max_edges: limits.max_edges },
        );

        let mut analysed = 0usize;
        let mut skipped = 0usize;
        let mut truncated = false;

        for file in &scan.files {
            if analysed + skipped >= limits.max_files {
                truncated = true;
                break;
            }
            if self.registry.analyzer_for(&file.language).is_none() {
                skipped += 1;
                continue;
            }

            match read_source(&canonical_root, &file.path, limits.max_source_bytes) {
                Ok(source) => {
                    let mut analysis = self.registry.analyze(file, &source)?;
                    if !limits.include_type_only {
                        analysis.imports.retain(|import| !import.type_only);
                    }
                    if analysis.parse_failed {
                        builder = builder.add_failure(
                            &analysis.path,
                            analysis.parse_error.as_deref().unwrap_or("parse error"),
                        );
                    }
                    builder = builder.add_file(&analysis, &resolver);
                    analysed += 1;
                }
                Err(reason) => {
                    builder = builder.add_failure(&file.path, &reason);
                    skipped += 1;
                }
            }
        }

        let mut graph = builder.build(started.elapsed().as_millis().min(u64::MAX as u128) as u64);
        graph.summary.files_analyzed = analysed;
        graph.summary.files_skipped = skipped;
        graph.summary.truncated |= truncated;
        Ok(graph)
    }
}

/// Read one source file safely: canonical containment check, no symlink
/// following, size bound, and strict UTF-8 decoding.
fn read_source(root: &Path, relative: &str, max_bytes: u64) -> Result<String, String> {
    if relative.split(['/', '\\']).any(|part| part == "..") {
        return Err("path escapes the repository root".to_owned());
    }
    let path = canonicalize(root.join(relative)).map_err(|_| "file could not be opened".to_owned())?;
    if !path.starts_with(root) {
        return Err("path escapes the repository root".to_owned());
    }
    let metadata = std::fs::symlink_metadata(&path)
        .map_err(|_| "file metadata could not be read".to_owned())?;
    if metadata.file_type().is_symlink() {
        return Err("symlinks are not followed".to_owned());
    }
    if metadata.len() > max_bytes {
        return Err(format!("file exceeds the {max_bytes} byte analysis limit"));
    }
    let bytes = std::fs::read(&path).map_err(|_| "file could not be read".to_owned())?;
    String::from_utf8(bytes).map_err(|_| "file is not valid UTF-8".to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::{FileRecord, ScanResult};
    use std::fs;

    struct TempRepo {
        path: std::path::PathBuf,
    }

    impl TempRepo {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!(
                "codeatlas-analysis-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
            fs::create_dir_all(&path).expect("create temp repo");
            Self { path }
        }

        fn write(&self, relative: &str, contents: &[u8]) {
            let target = self.path.join(relative);
            fs::create_dir_all(target.parent().unwrap()).expect("create parent");
            fs::write(target, contents).expect("write file");
        }
    }

    impl Drop for TempRepo {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    fn scan(repo: &TempRepo, paths: &[&str]) -> ScanResult {
        ScanResult {
            root: repo.path.to_string_lossy().into_owned(),
            scanned_at: "2026-01-01T00:00:00Z".to_owned(),
            files: paths
                .iter()
                .map(|path| FileRecord {
                    path: (*path).to_owned(),
                    language: if path.ends_with(".tsx") { "TSX" } else { "TypeScript" }.to_owned(),
                    size_bytes: 10,
                })
                .collect(),
            languages: Vec::new(),
            skipped: 0,
            truncated: false,
            warnings: Vec::new(),
        }
    }

    #[test]
    fn analysis_options_are_clamped() {
        let limits = AnalysisOptions {
            max_source_bytes: u64::MAX,
            max_files: usize::MAX,
            max_edges: usize::MAX,
            include_type_only: false,
        }
        .sanitized();
        assert_eq!(limits.max_source_bytes, HARD_MAX_SOURCE_BYTES);
        assert_eq!(limits.max_files, HARD_MAX_FILES);
        assert_eq!(limits.max_edges, HARD_MAX_EDGES);
    }

    #[test]
    fn analyses_a_small_repository_end_to_end() {
        let repo = TempRepo::new();
        repo.write("src/a.ts", b"import { helper } from './b';\nexport const a = helper();\n");
        repo.write("src/b.ts", b"export function helper() { return 1; }\n");
        let result = AnalysisEngine::new()
            .analyze(&repo.path, &scan(&repo, &["src/a.ts", "src/b.ts"]), &AnalysisOptions::default())
            .expect("analyze");
        assert_eq!(result.summary.files_analyzed, 2);
        assert!(result.edges.iter().any(|edge| edge.from == "src/a.ts" && edge.to == "src/b.ts"));
        assert!(result.parse_failures.is_empty());
        assert!(result.summary.symbols >= 2);
    }

    #[test]
    fn invalid_utf8_and_oversize_files_are_reported_and_analysis_continues() {
        let repo = TempRepo::new();
        repo.write("bad.ts", b"\xff\xfe\x00");
        repo.write("large.ts", &vec![b'x'; 200]);
        repo.write("good.ts", b"import x from 'pkg';\n");
        let options = AnalysisOptions {
            max_source_bytes: 100,
            ..AnalysisOptions::default()
        };
        let result = AnalysisEngine::new()
            .analyze(&repo.path, &scan(&repo, &["bad.ts", "large.ts", "good.ts"]), &options)
            .expect("analyze");
        assert_eq!(result.summary.files_analyzed, 1);
        assert_eq!(result.summary.files_skipped, 2);
        assert_eq!(result.parse_failures.len(), 2);
        assert_eq!(result.summary.external_dependencies, 1);
    }

    #[test]
    fn type_only_imports_can_be_excluded() {
        let repo = TempRepo::new();
        repo.write(
            "a.ts",
            b"import type { T } from 'types-pkg';\nimport { value } from 'value-pkg';\n",
        );
        let options = AnalysisOptions { include_type_only: false, ..AnalysisOptions::default() };
        let result = AnalysisEngine::new()
            .analyze(&repo.path, &scan(&repo, &["a.ts"]), &options)
            .expect("analyze");
        assert_eq!(result.summary.external_dependencies, 1);
        assert!(result.external.iter().any(|dependency| dependency.package == "value-pkg"));
        assert!(!result.external.iter().any(|dependency| dependency.package == "types-pkg"));
    }

    #[test]
    fn respects_analysis_file_cap() {
        let repo = TempRepo::new();
        for index in 0..4 {
            repo.write(&format!("f{index}.ts"), b"export const x = 1;\n");
        }
        let options = AnalysisOptions { max_files: 2, ..AnalysisOptions::default() };
        let result = AnalysisEngine::new()
            .analyze(&repo.path, &scan(&repo, &["f0.ts", "f1.ts", "f2.ts", "f3.ts"]), &options)
            .expect("analyze");
        assert_eq!(result.summary.files_analyzed, 2);
        assert!(result.summary.truncated);
    }
}

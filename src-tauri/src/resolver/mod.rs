//! Layer 4b: Dependency Resolution.
//!
//! Deterministic, read-only resolution of import specifiers against the file
//! inventory produced by the scanner. No filesystem access is performed here:
//! the resolver only works with normalized repository-relative paths.

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::analysis::{Import, ImportKind};

const EXTENSIONS: &[&str] = &[".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".d.ts"];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolutionKind {
    Internal,
    External,
    Unresolved,
    Unsupported,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolution {
    pub kind: ResolutionKind,
    /// Normalized repository-relative path, package name, or original specifier.
    pub target: String,
    pub reason: Option<String>,
}

impl Resolution {
    fn internal(target: String) -> Self {
        Self { kind: ResolutionKind::Internal, target, reason: None }
    }
    fn external(target: String) -> Self {
        Self { kind: ResolutionKind::External, target, reason: None }
    }
    fn unresolved(target: String, reason: &str) -> Self {
        Self { kind: ResolutionKind::Unresolved, target, reason: Some(reason.to_owned()) }
    }
    fn unsupported(target: String, reason: &str) -> Self {
        Self { kind: ResolutionKind::Unsupported, target, reason: Some(reason.to_owned()) }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct PathAlias {
    pattern: String,
    targets: Vec<String>,
    base: String,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct TsConfigFile {
    compiler_options: Option<CompilerOptions>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct CompilerOptions {
    base_url: Option<String>,
    paths: Option<BTreeMap<String, Vec<String>>>,
}

/// Parse a tsconfig's compilerOptions. Strict JSON is tried first, then a
/// conservative JSONC pass that strips comments and trailing commas.
fn parse_tsconfig(source: &str) -> Option<TsConfigFile> {
    if let Ok(config) = serde_json::from_str::<TsConfigFile>(source) {
        return Some(config);
    }
    let cleaned = strip_jsonc(source);
    serde_json::from_str::<TsConfigFile>(&cleaned).ok()
}

fn strip_jsonc(source: &str) -> String {
    let bytes = source.as_bytes();
    let mut out = String::with_capacity(source.len());
    let mut i = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    while i < bytes.len() {
        let byte = bytes[i];
        if in_string {
            out.push(byte as char);
            if escaped {
                escaped = false;
            } else if byte == b'\\' {
                escaped = true;
            } else if byte == b'"' {
                in_string = false;
            }
            i += 1;
            continue;
        }
        if byte == b'"' {
            in_string = true;
            out.push('"');
            i += 1;
            continue;
        }
        if byte == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            while i < bytes.len() && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if byte == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < bytes.len() && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(bytes.len());
            continue;
        }
        out.push(byte as char);
        i += 1;
    }

    // Remove trailing commas before `}` or `]`.
    let chars: Vec<char> = out.chars().collect();
    let mut result = String::with_capacity(out.len());
    let mut string = false;
    let mut escaped = false;
    for (index, ch) in chars.iter().enumerate() {
        if string {
            result.push(*ch);
            if escaped {
                escaped = false;
            } else if *ch == '\\' {
                escaped = true;
            } else if *ch == '"' {
                string = false;
            }
            continue;
        }
        if *ch == '"' {
            string = true;
            result.push(*ch);
            continue;
        }
        if *ch == ',' {
            // Look ahead past whitespace so `, }` and `,\n]` are handled too.
            let next_significant = chars
                .iter()
                .skip(index + 1)
                .find(|c| !c.is_whitespace())
                .copied();
            if next_significant.is_some_and(|c| c == '}' || c == ']') {
                continue;
            }
        }
        result.push(*ch);
    }
    result
}

fn normalize_dir(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    parts.join("/")
}

/// Like `normalize_dir`, but rejects `..` segments that escape the root.
fn normalize_checked(path: &str) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split(['/', '\\']) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// Resolve specifiers using only the in-memory inventory.
pub struct Resolver {
    files: std::collections::BTreeSet<String>,
    aliases: Vec<PathAlias>,
}

impl Resolver {
    pub fn new(files: &[crate::models::FileRecord], tsconfig_source: Option<&str>) -> Self {
        let files = files.iter().map(|file| file.path.clone()).collect();
        let aliases = tsconfig_source
            .and_then(parse_tsconfig)
            .and_then(|config| config.compiler_options)
            .map(|options| build_aliases(options))
            .unwrap_or_default();
        Self { files, aliases }
    }

    pub fn resolve(&self, importer: &str, import: &Import) -> Resolution {
        let specifier = import.source.as_str();
        if specifier.is_empty() {
            return Resolution::unsupported(specifier.to_owned(), "empty specifier");
        }
        if import.kind == ImportKind::Dynamic || import.kind == ImportKind::Require {
            // These were only recorded when the argument was a static string.
            // They follow the same resolution rules as ordinary imports.
            return self.resolve_specifier(importer, specifier);
        }
        self.resolve_specifier(importer, specifier)
    }

    fn resolve_specifier(&self, importer: &str, specifier: &str) -> Resolution {
        if specifier.starts_with('.') || specifier.starts_with('/') {
            let base = if specifier.starts_with('/') {
                String::new()
            } else {
                normalize_dir(importer.rsplit_once('/').map(|(dir, _)| dir).unwrap_or(""))
            };
            let joined = match normalize_checked(&format!("{base}/{specifier}")) {
                Some(joined) => joined,
                None => {
                    return Resolution::unresolved(
                        specifier.to_owned(),
                        "relative path escapes the repository root",
                    )
                }
            };
            return match self.find_candidate(&joined) {
                Some(path) => Resolution::internal(path),
                None => Resolution::unresolved(
                    specifier.to_owned(),
                    "relative target not present in the scanned inventory",
                ),
            };
        }

        if let Some(resolved) = self.resolve_alias(specifier) {
            return match self.find_candidate(&resolved) {
                Some(path) => Resolution::internal(path),
                None => Resolution::unresolved(
                    specifier.to_owned(),
                    "path alias target not present in the scanned inventory",
                ),
            };
        }

        // Some projects use bare repository-root-relative imports. Only claim
        // an internal target when a real file exists; otherwise this is an
        // external package, never a "missing local file".
        let root_relative = normalize_dir(specifier);
        if let Some(path) = self.find_candidate(&root_relative) {
            return Resolution::internal(path);
        }

        if specifier.starts_with('#') {
            return Resolution::unsupported(specifier.to_owned(), "package imports map not configured");
        }

        Resolution::external(package_name(specifier).to_owned())
    }

    fn resolve_alias(&self, specifier: &str) -> Option<String> {
        let mut best: Option<(&PathAlias, usize)> = None;
        for alias in &self.aliases {
            if let Some(capture) = match_alias(&alias.pattern, specifier) {
                let score = alias.pattern.len();
                if best.is_none_or(|(_, previous)| score > previous) {
                    best = Some((alias, score));
                    let _ = capture;
                }
            }
        }
        let (alias, _) = best?;
        let capture = match_alias(&alias.pattern, specifier)?;
        let substituted: Vec<String> = alias
            .targets
            .iter()
            .map(|target| normalize_dir(&target.replace('*', &capture)))
            .collect();
        for candidate in substituted {
            let joined = if alias.base.is_empty() {
                candidate
            } else {
                normalize_dir(&format!("{}/{candidate}", alias.base))
            };
            if self.find_candidate(&joined).is_some() {
                return Some(joined);
            }
        }
        None
    }

    fn find_candidate(&self, base: &str) -> Option<String> {
        if self.files.contains(base) {
            return Some(base.to_owned());
        }
        for extension in EXTENSIONS {
            let candidate = format!("{base}{extension}");
            if self.files.contains(&candidate) {
                return Some(candidate);
            }
        }
        for extension in EXTENSIONS {
            let candidate = normalize_dir(&format!("{base}/index{extension}"));
            if self.files.contains(&candidate) {
                return Some(candidate);
            }
        }
        None
    }
}

fn build_aliases(options: CompilerOptions) -> Vec<PathAlias> {
    let base = options.base_url.map(|value| normalize_dir(&value)).unwrap_or_default();
    let Some(paths) = options.paths else {
        return Vec::new();
    };
    let mut aliases: Vec<PathAlias> = paths
        .into_iter()
        .map(|(pattern, targets)| PathAlias { pattern, targets, base: base.clone() })
        .collect();
    aliases.sort_by(|a, b| b.pattern.len().cmp(&a.pattern.len()).then(a.pattern.cmp(&b.pattern)));
    aliases
}

fn match_alias<'a>(pattern: &str, specifier: &'a str) -> Option<String> {
    if let Some((prefix, suffix)) = pattern.split_once('*') {
        if specifier.starts_with(prefix)
            && specifier.ends_with(suffix)
            && specifier.len() >= prefix.len() + suffix.len()
        {
            let end = specifier.len() - suffix.len();
            return Some(specifier[prefix.len()..end].to_owned());
        }
        None
    } else if pattern == specifier {
        Some(String::new())
    } else {
        None
    }
}

fn package_name(specifier: &str) -> &str {
    let mut parts = specifier.split('/');
    let first = parts.next().unwrap_or(specifier);
    if first.starts_with('@') {
        let second = parts.next().unwrap_or("");
        if second.is_empty() {
            first
        } else {
            // Include the slash without allocating a String.
            &specifier[..first.len() + 1 + second.len()]
        }
    } else {
        first
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::FileRecord;

    fn inventory(paths: &[&str]) -> Vec<FileRecord> {
        paths
            .iter()
            .map(|path| FileRecord {
                path: (*path).to_owned(),
                language: "TypeScript".to_owned(),
                size_bytes: 10,
            })
            .collect()
    }

    fn importer(language: ImportKind, source: &str) -> Import {
        Import {
            source: source.to_owned(),
            names: Vec::new(),
            line: 1,
            column: 1,
            kind: language,
            type_only: false,
        }
    }

    #[test]
    fn resolves_relative_files_extensions_and_index_files() {
        let resolver = Resolver::new(
            &inventory(&["src/app.ts", "src/lib/util.ts", "src/lib/index.ts", "root.ts"]),
            None,
        );
        assert_eq!(
            resolver.resolve("src/app.ts", &importer(ImportKind::Named, "./lib/util")),
            Resolution::internal("src/lib/util.ts".to_owned())
        );
        assert_eq!(
            resolver.resolve("src/app.ts", &importer(ImportKind::Default, "./lib/util.ts")),
            Resolution::internal("src/lib/util.ts".to_owned())
        );
        assert_eq!(
            resolver.resolve("src/app.ts", &importer(ImportKind::Named, "./lib")),
            Resolution::internal("src/lib/index.ts".to_owned())
        );
        assert_eq!(
            resolver.resolve("src/app.ts", &importer(ImportKind::Named, "../root")),
            Resolution::internal("root.ts".to_owned())
        );
    }

    #[test]
    fn rejects_relative_path_traversal_outside_root() {
        let resolver = Resolver::new(&inventory(&["src/app.ts", "secret.ts"]), None);
        let result = resolver.resolve("src/app.ts", &importer(ImportKind::Named, "../../secret"));
        assert_eq!(result.kind, ResolutionKind::Unresolved);
    }

    #[test]
    fn external_packages_are_not_reported_as_missing_local_files() {
        let resolver = Resolver::new(&inventory(&["src/app.ts"]), None);
        assert_eq!(
            resolver.resolve("src/app.ts", &importer(ImportKind::Named, "react")),
            Resolution::external("react".to_owned())
        );
        assert_eq!(
            resolver.resolve("src/app.ts", &importer(ImportKind::Named, "@scope/pkg/subpath")),
            Resolution::external("@scope/pkg".to_owned())
        );
    }

    #[test]
    fn resolves_typescript_path_aliases() {
        let config = r#"{
          "compilerOptions": {
            "baseUrl": ".",
            "paths": { "@app/*": ["src/*"], "exact": ["src/lib/util.ts"] }
          }
        }"#;
        let resolver = Resolver::new(
            &inventory(&["src/app.ts", "src/lib/util.ts"]),
            Some(config),
        );
        assert_eq!(
            resolver.resolve("src/app.ts", &importer(ImportKind::Named, "@app/lib/util")),
            Resolution::internal("src/lib/util.ts".to_owned())
        );
        assert_eq!(
            resolver.resolve("src/app.ts", &importer(ImportKind::Named, "exact")),
            Resolution::internal("src/lib/util.ts".to_owned())
        );
    }

    #[test]
    fn handles_jsonc_comments_and_trailing_commas() {
        let config = "{\n // comment\n \"compilerOptions\": { \"baseUrl\": \".\", \"paths\": { \"@x/*\": [\"src/*\",], }, }, \n}";
        let resolver = Resolver::new(&inventory(&["src/a.ts"]), Some(config));
        assert_eq!(
            resolver.resolve("src/a.ts", &importer(ImportKind::Named, "@x/a")),
            Resolution::internal("src/a.ts".to_owned())
        );
    }

    #[test]
    fn unresolved_and_unsupported_are_distinct() {
        let resolver = Resolver::new(&inventory(&["src/app.ts"]), None);
        let missing = resolver.resolve("src/app.ts", &importer(ImportKind::Named, "./missing"));
        assert_eq!(missing.kind, ResolutionKind::Unresolved);
        let dynamic = resolver.resolve("src/app.ts", &importer(ImportKind::Require, "#alias"));
        assert_eq!(dynamic.kind, ResolutionKind::Unsupported);
    }

    #[test]
    fn deterministic_for_identical_inputs() {
        let files = inventory(&["src/a.ts", "src/b.ts"]);
        let first = Resolver::new(&files, None);
        let second = Resolver::new(&files, None);
        assert_eq!(
            first.resolve("src/a.ts", &importer(ImportKind::Named, "./b")),
            second.resolve("src/a.ts", &importer(ImportKind::Named, "./b"))
        );
    }

    #[test]
    fn parses_compiler_options_from_valid_tsconfig() {
        let config = r#"{"compilerOptions":{"baseUrl":".","paths":{"@app/*":["src/*"]}}}"#;
        let parsed = parse_tsconfig(config).expect("parse");
        let options = parsed.compiler_options.expect("options");
        assert_eq!(options.base_url.as_deref(), Some("."));
        assert!(options.paths.is_some_and(|paths| paths.contains_key("@app/*")));
    }

    #[test]
    fn normalization_is_stable_on_windows_separators() {
        // Inventory paths are normalized to forward slashes by the scanner.
        assert_eq!(normalize_dir("src\\lib\\..\\util"), "src/util");
        assert_eq!(normalize_dir("./src//lib/"), "src/lib");
    }
}

//! Layer 2: Repository Scanner.
//!
//! Metadata-only, gitignore-aware directory walk. It never opens source files,
//! never evaluates build scripts and never follows symlinks.

use std::collections::BTreeMap;
use std::path::Path;

use chrono::Utc;
use dunce::canonicalize;
use ignore::WalkBuilder;

use crate::error::AppError;
use crate::language;
use crate::models::{FileRecord, LanguageStat, ScanOptions, ScanResult};

/// Directories removed from every scan, even if the repository's `.gitignore`
/// does not list them. These are generated artifacts, dependency caches or VCS
/// internals — none of them are authored architecture.
pub const DEFAULT_EXCLUDED_DIRS: &[&str] = &[
    ".git",
    ".hg",
    ".svn",
    "node_modules",
    "bower_components",
    ".venv",
    "venv",
    "env",
    "__pycache__",
    ".mypy_cache",
    ".pytest_cache",
    ".tox",
    ".nox",
    "target",
    "dist",
    "build",
    "out",
    ".next",
    ".nuxt",
    ".svelte-kit",
    ".turbo",
    ".parcel-cache",
    ".cache",
    "coverage",
    ".idea",
    ".vscode",
    ".gradle",
    "vendor",
    ".terraform",
    "site-packages",
    "Pods",
    "DerivedData",
];

/// Files that commonly hold credentials. They are neither indexed nor read.
pub const SENSITIVE_FILE_NAMES: &[&str] = &[
    ".env",
    ".env.local",
    ".env.production",
    ".env.development",
    ".git-credentials",
    ".npmrc",
    ".pypirc",
    ".htpasswd",
    "credentials.json",
    "id_rsa",
    "id_ed25519",
    "id_ecdsa",
];

const SENSITIVE_EXTENSIONS: &[&str] = &["pem", "key", "p12", "pfx", "jks", "keystore"];

fn is_excluded_dir_name(name: &str) -> bool {
    DEFAULT_EXCLUDED_DIRS
        .iter()
        .any(|excluded| name.eq_ignore_ascii_case(excluded))
}

fn is_sensitive_file_name(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    if lower.starts_with(".env.") || lower == ".env" {
        return true;
    }
    if SENSITIVE_FILE_NAMES
        .iter()
        .any(|sensitive| lower == *sensitive)
    {
        return true;
    }
    Path::new(&lower)
        .extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| SENSITIVE_EXTENSIONS.contains(&ext))
}

/// Root-relative paths use `/` on every platform so graph node IDs are stable.
fn relative_path(path: &Path, root: &Path) -> Option<String> {
    let relative = path.strip_prefix(root).ok()?;
    let text = relative.to_string_lossy().replace('\\', "/");
    if text.is_empty() || text.starts_with("../") {
        None
    } else {
        Some(text)
    }
}

/// Scan a repository root and return its file inventory.
///
/// Security properties:
/// - `root` is canonicalized; entries outside it are discarded (traversal guard).
/// - Symlinks are not followed and symlink entries are skipped.
/// - Files above `max_file_bytes` are counted but never opened.
/// - Sensitive names are excluded before any metadata is recorded.
/// - Nothing in the repository is executed, uploaded or sent to an AI model.
pub fn scan(path: &Path, options: &ScanOptions) -> Result<ScanResult, AppError> {
    let options = options.clone().sanitized();

    if path.as_os_str().is_empty() {
        return Err(AppError::InvalidPath("path is empty".to_owned()));
    }

    let root = canonicalize(path)
        .map_err(|_| AppError::NotFound(path.to_string_lossy().into_owned()))?;

    if !root.is_dir() {
        return Err(AppError::NotADirectory(
            root.to_string_lossy().into_owned(),
        ));
    }

    let mut builder = WalkBuilder::new(&root);
    builder
        .hidden(!options.include_hidden)
        .parents(false)
        .ignore(true)
        .git_ignore(true)
        .git_global(false)
        .git_exclude(true)
        .require_git(false)
        .follow_links(false)
        .filter_entry(|entry| {
            let file_type = match entry.file_type() {
                Some(kind) => kind,
                None => return false,
            };
            if file_type.is_symlink() {
                return false;
            }
            if file_type.is_dir() {
                let name = entry.file_name().to_string_lossy();
                return !is_excluded_dir_name(&name);
            }
            if file_type.is_file() {
                let name = entry.file_name().to_string_lossy();
                return !is_sensitive_file_name(&name);
            }
            false
        });

    let mut files = Vec::new();
    let mut by_language: BTreeMap<String, (usize, u64)> = BTreeMap::new();
    let mut skipped = 0usize;
    let mut truncated = false;
    let mut warnings = Vec::new();
    let mut size_warning_emitted = false;

    for entry in builder.build() {
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                warnings.push(format!("Skipped unreadable entry: {error}"));
                continue;
            }
        };

        if !entry.file_type().is_some_and(|kind| kind.is_file()) {
            continue;
        }

        // Defence in depth: canonicalize again and verify containment.
        let canonical = match canonicalize(entry.path()) {
            Ok(canonical) => canonical,
            Err(_) => {
                skipped += 1;
                continue;
            }
        };
        if !canonical.starts_with(&root) {
            skipped += 1;
            warnings.push("Skipped a path outside the repository root".to_owned());
            continue;
        }

        let size_bytes = match entry.metadata() {
            Ok(metadata) => metadata.len(),
            Err(_) => {
                skipped += 1;
                continue;
            }
        };

        if size_bytes > options.max_file_bytes {
            skipped += 1;
            if !size_warning_emitted {
                warnings.push(format!(
                    "Some files exceed the {} byte size limit and were not opened",
                    options.max_file_bytes
                ));
                size_warning_emitted = true;
            }
            continue;
        }

        let path = match relative_path(entry.path(), &root) {
            Some(path) => path,
            None => {
                skipped += 1;
                continue;
            }
        };

        if files.len() >= options.max_files {
            truncated = true;
            break;
        }

        let language = language::detect(entry.path()).to_owned();
        let stats = by_language.entry(language.clone()).or_insert((0, 0));
        stats.0 += 1;
        stats.1 += size_bytes;

        files.push(FileRecord {
            path,
            language,
            size_bytes,
        });
    }

    let languages = by_language
        .into_iter()
        .map(|(language, (file_count, bytes))| LanguageStat {
            language,
            files: file_count,
            bytes,
        })
        .collect();

    Ok(ScanResult {
        root: root.to_string_lossy().into_owned(),
        scanned_at: Utc::now().to_rfc3339(),
        files,
        languages,
        skipped,
        truncated,
        warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT_DIR: AtomicUsize = AtomicUsize::new(0);

    struct TempRepo {
        path: PathBuf,
    }

    impl TempRepo {
        fn new(label: &str) -> Self {
            let id = NEXT_DIR.fetch_add(1, Ordering::SeqCst);
            let path = std::env::temp_dir().join(format!(
                "codeatlas-scan-test-{label}-{}-{id}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&path);
            fs::create_dir_all(&path).expect("create temp repo");
            Self { path }
        }

        fn write(&self, relative: &str, bytes: &[u8]) {
            let target = self.path.join(relative);
            fs::create_dir_all(target.parent().unwrap()).expect("create parent");
            fs::write(target, bytes).expect("write file");
        }
    }

    impl Drop for TempRepo {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.path);
        }
    }

    #[test]
    fn skips_vcs_dependencies_venvs_and_secrets() {
        let repo = TempRepo::new("excludes");
        repo.write("src/main.rs", b"fn main() {}");
        repo.write("README.md", b"# Example");
        repo.write(".env", b"SECRET=do-not-read");
        repo.write(".env.local", b"SECRET=do-not-read");
        repo.write("node_modules/pkg/index.js", b"module.exports = {};");
        repo.write(".git/config", b"[core]");
        repo.write("venv/lib/mod.py", b"pass");
        repo.write("target/debug/out.rs", b"fn generated() {}");
        repo.write("certs/server.pem", b"FAKE-TEST-CERTIFICATE-NOT-A-SECRET");

        let result = scan(&repo.path, &ScanOptions::default()).expect("scan");
        let mut paths: Vec<&str> = result.files.iter().map(|f| f.path.as_str()).collect();
        paths.sort_unstable();
        assert_eq!(paths, vec!["README.md", "src/main.rs"]);
        assert_eq!(result.languages.len(), 2);
        assert_eq!(result.skipped, 0);
    }

    #[test]
    fn normalizes_relative_paths_and_counts_languages() {
        let repo = TempRepo::new("paths");
        repo.write("src/ui/view.tsx", b"export const View = () => null;");
        repo.write("src/lib/api.rs", b"pub fn api() {}");
        repo.write("src/lib/empty.rs", b"");

        let result = scan(&repo.path, &ScanOptions::default()).expect("scan");
        assert!(result
            .files
            .iter()
            .any(|f| f.path == "src/ui/view.tsx" && f.language == "TSX"));
        let rust = result
            .languages
            .iter()
            .find(|l| l.language == "Rust")
            .expect("rust stats");
        assert_eq!(rust.files, 2);
        assert_eq!(rust.bytes, 15);
    }

    #[test]
    fn enforces_size_limit_and_file_cap() {
        let repo = TempRepo::new("limits");
        repo.write("small-a.rs", b"fn a() {}");
        repo.write("small-b.rs", b"fn b() {}");
        repo.write("large.rs", &vec![b'x'; 5_000]);

        let result = scan(
            &repo.path,
            &ScanOptions {
                max_file_bytes: 100,
                max_files: 2,
                include_hidden: false,
            },
        )
        .expect("scan");
        assert_eq!(result.files.len(), 2);
        assert_eq!(result.skipped, 1);
        assert_eq!(result.languages.len(), 1);
        assert!(!result.warnings.is_empty());
    }

    #[test]
    fn respects_hidden_option_but_never_includes_env_files() {
        let repo = TempRepo::new("hidden");
        repo.write("visible.rs", b"fn v() {}");
        repo.write(".hidden/notes.md", b"notes");
        repo.write(".env", b"SECRET=1");

        let hidden = scan(&repo.path, &ScanOptions::default()).expect("scan");
        assert_eq!(hidden.files.len(), 1);
        assert_eq!(hidden.files[0].path, "visible.rs");

        let included = scan(
            &repo.path,
            &ScanOptions {
                include_hidden: true,
                ..ScanOptions::default()
            },
        )
        .expect("scan");
        assert_eq!(included.files.len(), 2);
        assert!(included.files.iter().any(|f| f.path == ".hidden/notes.md"));
        assert!(!included.files.iter().any(|f| f.path == ".env"));
    }

    #[test]
    fn canonicalizes_root_and_rejects_invalid_paths() {
        let repo = TempRepo::new("canonical");
        let nested = repo.path.join("a/b");
        fs::create_dir_all(&nested).expect("create nested");
        repo.write("a/b/main.go", b"package main");

        let via_dotdot = nested.join("..").join("..");
        let result = scan(&via_dotdot, &ScanOptions::default()).expect("scan");
        // Windows CI temp paths may use 8.3 short names; compare canonical forms.
        let expected = canonicalize(&repo.path).expect("canonical temp path");
        assert_eq!(Path::new(&result.root), expected);

        assert!(scan(
            &repo.path.join("does-not-exist"),
            &ScanOptions::default()
        )
        .is_err());
        assert!(scan(Path::new(""), &ScanOptions::default()).is_err());
    }

    #[test]
    fn excludes_dir_names_case_insensitively() {
        assert!(is_excluded_dir_name("node_modules"));
        assert!(is_excluded_dir_name("NODE_MODULES"));
        assert!(is_excluded_dir_name("target"));
        assert!(!is_excluded_dir_name("src"));
    }

    #[test]
    fn flags_secret_like_names_without_reading_them() {
        assert!(is_sensitive_file_name(".env.production"));
        assert!(is_sensitive_file_name("server.PEM"));
        assert!(is_sensitive_file_name("credentials.json"));
        assert!(!is_sensitive_file_name("example.env.template"));
    }

    #[cfg(unix)]
    #[test]
    fn skips_symlinks() {
        use std::os::unix::fs::symlink;

        let repo = TempRepo::new("symlinks");
        repo.write("real.rs", b"fn real() {}");
        let outside = std::env::temp_dir().join(format!(
            "codeatlas-outside-{}-{}",
            std::process::id(),
            NEXT_DIR.fetch_add(1, Ordering::SeqCst)
        ));
        fs::write(&outside, b"fn outside() {}").expect("write outside");
        symlink(&outside, repo.path.join("link.rs")).expect("symlink");

        let result = scan(&repo.path, &ScanOptions::default()).expect("scan");
        assert_eq!(result.files.len(), 1);
        assert_eq!(result.files[0].path, "real.rs");
        let _ = fs::remove_file(outside);
    }
}

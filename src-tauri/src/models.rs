//! Shared data contracts between the Rust core and the React frontend.
//!
//! These structs are deliberately JSON-shaped (camelCase) and are mirrored in
//! `src/types/contracts.ts`. Keep both files in sync.

use serde::{Deserialize, Serialize};

/// Default limits are conservative on purpose: scanning is metadata-only, but
/// an unexpectedly large tree should never lock up the UI or exhaust memory.
pub const DEFAULT_MAX_FILE_BYTES: u64 = 2_000_000;
pub const DEFAULT_MAX_FILES: usize = 50_000;
pub const HARD_MAX_FILE_BYTES: u64 = 100_000_000;
pub const HARD_MAX_FILES: usize = 500_000;

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanOptions {
    /// Files larger than this are counted as skipped and are never opened.
    pub max_file_bytes: u64,
    /// Stop after this many indexed files; `truncated` is set when hit.
    pub max_files: usize,
    /// By default dot-files and dot-directories are excluded.
    pub include_hidden: bool,
}

impl Default for ScanOptions {
    fn default() -> Self {
        Self {
            max_file_bytes: DEFAULT_MAX_FILE_BYTES,
            max_files: DEFAULT_MAX_FILES,
            include_hidden: false,
        }
    }
}

impl ScanOptions {
    /// Clamp caller-supplied values into safe bounds. Never trust UI input.
    pub fn sanitized(mut self) -> Self {
        self.max_file_bytes = self.max_file_bytes.clamp(1, HARD_MAX_FILE_BYTES);
        self.max_files = self.max_files.clamp(1, HARD_MAX_FILES);
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileRecord {
    /// Root-relative, forward-slash path. Stable across Windows and Unix.
    pub path: String,
    pub language: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageStat {
    pub language: String,
    pub files: usize,
    pub bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanResult {
    /// Canonical absolute root path (local to the user's machine).
    pub root: String,
    /// RFC 3339 UTC timestamp.
    pub scanned_at: String,
    pub files: Vec<FileRecord>,
    pub languages: Vec<LanguageStat>,
    /// Files ignored because of size, symlinks, sensitive names or exclude rules.
    pub skipped: usize,
    pub truncated: bool,
    pub warnings: Vec<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scan_options_are_clamped() {
        let options = ScanOptions {
            max_file_bytes: u64::MAX,
            max_files: usize::MAX,
            include_hidden: false,
        }
        .sanitized();
        assert_eq!(options.max_file_bytes, HARD_MAX_FILE_BYTES);
        assert_eq!(options.max_files, HARD_MAX_FILES);
    }

    #[test]
    fn scan_options_reject_zero() {
        let options = ScanOptions {
            max_file_bytes: 0,
            max_files: 0,
            include_hidden: true,
        }
        .sanitized();
        assert_eq!(options.max_file_bytes, 1);
        assert_eq!(options.max_files, 1);
    }
}

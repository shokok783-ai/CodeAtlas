use std::path::Path;

use crate::error::AppError;
use crate::models::{ScanOptions, ScanResult};
use crate::scanner;

/// Scan a local repository and return its metadata inventory.
///
/// This command performs no writes and executes nothing from the repository.
#[tauri::command]
pub fn scan_repository(path: String, options: ScanOptions) -> Result<ScanResult, AppError> {
    scanner::scan(Path::new(&path), &options)
}

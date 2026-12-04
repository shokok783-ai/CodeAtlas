use std::path::Path;

use crate::analysis::{AnalysisEngine, AnalysisOptions};
use crate::error::AppError;
use crate::graph::DependencyGraph;
use crate::models::ScanOptions;
use crate::scanner;

/// Run a bounded static analysis of a local repository.
///
/// The scanner is re-run inside the command so the analyzed inventory and the
/// returned paths always agree. Nothing from the repository is executed.
#[tauri::command]
pub fn analyze_repository(path: String, options: AnalysisOptions) -> Result<DependencyGraph, AppError> {
    let root = Path::new(&path);
    let scan = scanner::scan(root, &ScanOptions::default())?;
    AnalysisEngine::new().analyze(root, &scan, &options)
}

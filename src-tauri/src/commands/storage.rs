use tauri::Manager;

use crate::error::AppError;
use crate::graph::DependencyGraph;
use crate::storage::{AnalysisStore, SqliteStore};

fn store(app: &tauri::AppHandle) -> Result<SqliteStore, AppError> {
    let directory = app
        .path()
        .app_data_dir()
        .map_err(|error| AppError::Scan(format!("app data directory: {error}")))?;
    SqliteStore::open(&directory.join("codeatlas.db"))
}

#[tauri::command]
pub fn cache_analysis(app: tauri::AppHandle, graph: DependencyGraph) -> Result<(), AppError> {
    store(&app)?.put(&graph.root, &graph)
}

#[tauri::command]
pub fn load_cached_analysis(
    app: tauri::AppHandle,
    root: String,
) -> Result<Option<DependencyGraph>, AppError> {
    store(&app)?.get(&root)
}

#[tauri::command]
pub fn clear_analysis_cache(app: tauri::AppHandle) -> Result<(), AppError> {
    store(&app)?.clear()
}

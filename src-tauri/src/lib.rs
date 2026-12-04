//! CodeAtlas Rust core.
//!
//! Layers 2-5 and 8 live here. Layer 1 and 6 are the React frontend.
//! Every module in this crate is reachable from Tauri commands only; repository
//! code is never imported, evaluated or executed.

#[allow(dead_code)]
pub mod ai;
pub mod analysis;
pub mod commands;
pub mod error;
pub mod graph;
pub mod language;
pub mod models;
pub mod resolver;
pub mod scanner;
pub mod storage;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .invoke_handler(tauri::generate_handler![
            commands::repository::scan_repository,
            commands::analysis::analyze_repository,
            commands::storage::cache_analysis,
            commands::storage::load_cached_analysis,
            commands::storage::clear_analysis_cache
        ])
        .run(tauri::generate_context!())
        .expect("failed to launch CodeAtlas");
}

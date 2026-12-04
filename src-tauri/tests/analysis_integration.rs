//! Fixture-based integration test for the full scan -> analyse -> graph path.
//! The fixture is intentionally small and contains deliberately hostile cases:
//! a secret file, a dependency directory, a malformed file and missing imports.

use std::collections::BTreeSet;
use std::path::Path;

use codeatlas_lib::analysis::{AnalysisEngine, AnalysisOptions};
use codeatlas_lib::commands::analysis::analyze_repository;
use codeatlas_lib::models::ScanOptions;
use codeatlas_lib::scanner;

fn fixture_root() -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample-ts")
}

#[test]
fn scans_then_analyses_the_fixture_repository() {
    let root = fixture_root();
    let scan = scanner::scan(&root, &ScanOptions::default()).expect("scan fixture");
    let paths: BTreeSet<&str> = scan.files.iter().map(|file| file.path.as_str()).collect();

    assert!(paths.contains("src/app.tsx"));
    assert!(paths.contains("tsconfig.json"));
    assert!(!paths.contains(".env"), "secret files must be excluded");
    assert!(!paths.iter().any(|path| path.starts_with("node_modules/")));

    let graph = AnalysisEngine::new()
        .analyze(&root, &scan, &AnalysisOptions::default())
        .expect("analyse fixture");

    assert_eq!(graph.summary.files_analyzed, 7);
    assert_eq!(graph.summary.files_skipped, 1); // tsconfig.json is not source

    let has_edge = |from: &str, to: &str| {
        graph.edges.iter().any(|edge| edge.from == from && edge.to == to)
    };
    assert!(has_edge("src/app.tsx", "src/utils.ts"), "path alias must resolve");
    assert!(has_edge("src/app.tsx", "external:react"));
    assert!(has_edge("src/app.tsx", "src/components/Button.tsx"));
    assert!(has_edge("src/app.tsx", "src/lazy.ts"), "static dynamic import resolves");
    assert!(has_edge("src/app.tsx", "src/side-effect.ts"));
    assert!(has_edge("src/legacy.js", "external:legacy-pkg"));

    let unresolved: Vec<&str> = graph
        .unresolved
        .iter()
        .map(|item| item.specifier.as_str())
        .collect();
    assert!(unresolved.contains(&"./does-not-exist"));
    assert!(unresolved.contains(&"./all-missing"));

    assert!(graph.unsupported.iter().any(|item| item.specifier == "moduleName"));
    assert!(graph.parse_failures.iter().any(|item| item.path == "src/broken.ts"));

    let symbol_names: BTreeSet<&str> =
        graph.symbols.iter().map(|symbol| symbol.name.as_str()).collect();
    for expected in ["App", "helper", "Config", "Alias", "Mode", "Button", "lazy", "sideEffect"] {
        assert!(symbol_names.contains(expected), "missing symbol {expected}");
    }
    assert!(graph
        .symbols
        .iter()
        .any(|symbol| symbol.name == "helper" && symbol.exported));

    // No duplicate nodes or edges, and identical inputs yield identical JSON.
    let node_ids: BTreeSet<&str> = graph.nodes.iter().map(|node| node.id.as_str()).collect();
    assert_eq!(node_ids.len(), graph.nodes.len());
    let edge_keys: BTreeSet<_> = graph
        .edges
        .iter()
        .map(|edge| {
            (
                edge.from.as_str(),
                edge.to.as_str(),
                edge.specifier.as_str(),
                edge.line,
                edge.column,
            )
        })
        .collect();
    assert_eq!(edge_keys.len(), graph.edges.len());

    let second = AnalysisEngine::new()
        .analyze(&root, &scan, &AnalysisOptions::default())
        .expect("second analysis");
    let mut first = graph.clone();
    let mut second = second;
    // Elapsed time is expected to vary; everything else must be identical.
    first.summary.analysis_duration_ms = 0;
    second.summary.analysis_duration_ms = 0;
    assert_eq!(
        serde_json::to_string(&first).expect("first json"),
        serde_json::to_string(&second).expect("second json")
    );
}

#[test]
fn tauri_analysis_command_returns_the_same_contract() {
    let root = fixture_root();
    let graph = analyze_repository(
        root.to_string_lossy().into_owned(),
        AnalysisOptions::default(),
    )
    .expect("command");
    assert_eq!(graph.summary.files_analyzed, 7);
    assert!(graph.edges.iter().any(|edge| edge.to == "external:react"));
    let expected_root = dunce::canonicalize(&root).expect("canonical fixture path");
    assert_eq!(graph.root, expected_root.to_string_lossy());
}

//! Layer 5: Dependency Graph Engine.
//!
//! Builds a deterministic directed graph from analyzer output. Direction is
//! always importer -> dependency. Nodes and edges are deduplicated and sorted
//! so identical inputs produce byte-identical JSON.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::analysis::{FileAnalysis, ImportKind, Symbol};
use crate::resolver::{ResolutionKind, Resolver};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum NodeKind {
    File,
    Module,
    Directory,
    ExternalPackage,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DependencyNode {
    /// For internal nodes: normalized repository-relative path with `/`.
    /// For external packages: `external:<package>`.
    pub id: String,
    pub label: String,
    pub kind: NodeKind,
    pub language: String,
    pub path: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum EdgeKind {
    Default,
    Named,
    Namespace,
    SideEffect,
    Reexport,
    Dynamic,
    Require,
}

impl From<ImportKind> for EdgeKind {
    fn from(kind: ImportKind) -> Self {
        match kind {
            ImportKind::Default => Self::Default,
            ImportKind::Named => Self::Named,
            ImportKind::Namespace => Self::Namespace,
            ImportKind::SideEffect => Self::SideEffect,
            ImportKind::Reexport => Self::Reexport,
            ImportKind::Dynamic => Self::Dynamic,
            ImportKind::Require => Self::Require,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DependencyEdge {
    pub from: String,
    pub to: String,
    pub specifier: String,
    pub kind: EdgeKind,
    pub type_only: bool,
    pub line: u32,
    pub column: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnresolvedImport {
    pub source: String,
    pub specifier: String,
    pub line: u32,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnsupportedReference {
    pub source: String,
    pub specifier: String,
    pub line: u32,
    pub reason: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ParseFailure {
    pub path: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExternalDependency {
    pub package: String,
    pub importers: usize,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AnalysisSummary {
    pub files_analyzed: usize,
    pub files_skipped: usize,
    pub nodes: usize,
    pub internal_edges: usize,
    pub external_dependencies: usize,
    pub unresolved_imports: usize,
    pub unsupported_references: usize,
    pub parse_failures: usize,
    pub symbols: usize,
    pub analysis_duration_ms: u64,
    pub truncated: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DependencyGraph {
    pub root: String,
    pub nodes: Vec<DependencyNode>,
    pub edges: Vec<DependencyEdge>,
    pub unresolved: Vec<UnresolvedImport>,
    pub unsupported: Vec<UnsupportedReference>,
    pub external: Vec<ExternalDependency>,
    pub parse_failures: Vec<ParseFailure>,
    /// Deterministic, deduplicated symbol inventory across analyzed files.
    pub symbols: Vec<Symbol>,
    pub summary: AnalysisSummary,
}

/// Limits applied while assembling the graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GraphLimits {
    pub max_edges: usize,
}

type EdgeKey = (String, String, String, EdgeKind, bool, u32, u32);

pub struct GraphBuilder {
    root: String,
    nodes: BTreeMap<String, DependencyNode>,
    edges: BTreeSet<EdgeKey>,
    unresolved: BTreeSet<(String, String, u32, String)>,
    unsupported: BTreeSet<(String, String, u32, String)>,
    external_importers: BTreeMap<String, BTreeSet<String>>,
    parse_failures: BTreeSet<(String, String)>,
    symbols: BTreeSet<(String, String, crate::analysis::SymbolKind, u32, u32, bool)>,
    limits: GraphLimits,
    truncated: bool,
}

impl GraphBuilder {
    pub fn new(root: String, limits: GraphLimits) -> Self {
        Self {
            root,
            nodes: BTreeMap::new(),
            edges: BTreeSet::new(),
            unresolved: BTreeSet::new(),
            unsupported: BTreeSet::new(),
            external_importers: BTreeMap::new(),
            parse_failures: BTreeSet::new(),
            symbols: BTreeSet::new(),
            limits,
            truncated: false,
        }
    }

    pub fn add_file(mut self, analysis: &FileAnalysis, resolver: &Resolver) -> Self {
        self.nodes.insert(
            analysis.path.clone(),
            DependencyNode {
                id: analysis.path.clone(),
                label: analysis.path.rsplit('/').next().unwrap_or(&analysis.path).to_owned(),
                kind: NodeKind::File,
                language: analysis.language.clone(),
                path: Some(analysis.path.clone()),
            },
        );
        for symbol in &analysis.symbols {
            self.symbols.insert((
                symbol.path.clone(),
                symbol.name.clone(),
                symbol.kind,
                symbol.line,
                symbol.column,
                symbol.exported,
            ));
        }

        for unsupported in &analysis.unsupported {
            self.unsupported.insert((
                analysis.path.clone(),
                unsupported.expression.clone(),
                unsupported.line,
                "dynamic or non-literal reference cannot be resolved statically".to_owned(),
            ));
        }

        for import in &analysis.imports {
            if self.edges.len() >= self.limits.max_edges {
                self.truncated = true;
                break;
            }
            let resolution = resolver.resolve(&analysis.path, import);
            match resolution.kind {
                ResolutionKind::Internal => {
                    let target = resolution.target;
                    self.edges.insert((
                        analysis.path.clone(),
                        target.clone(),
                        import.source.clone(),
                        EdgeKind::from(import.kind),
                        import.type_only,
                        import.line,
                        import.column,
                    ));
                    // Reference the target node even if it was not analyzed
                    // (for example a supported file excluded by file limits).
                    self.nodes.entry(target.clone()).or_insert_with(|| DependencyNode {
                        id: target.clone(),
                        label: target.rsplit('/').next().unwrap_or(&target).to_owned(),
                        kind: NodeKind::Module,
                        language: "Unknown".to_owned(),
                        path: Some(target),
                    });
                }
                ResolutionKind::External => {
                    let target = resolution.target;
                    let id = format!("external:{target}");
                    self.nodes.entry(id.clone()).or_insert_with(|| DependencyNode {
                        id: id.clone(),
                        label: target.clone(),
                        kind: NodeKind::ExternalPackage,
                        language: "package".to_owned(),
                        path: None,
                    });
                    self.external_importers
                        .entry(target)
                        .or_default()
                        .insert(analysis.path.clone());
                    self.edges.insert((
                        analysis.path.clone(),
                        id,
                        import.source.clone(),
                        EdgeKind::from(import.kind),
                        import.type_only,
                        import.line,
                        import.column,
                    ));
                }
                ResolutionKind::Unresolved => {
                    self.unresolved.insert((
                        analysis.path.clone(),
                        resolution.target,
                        import.line,
                        resolution.reason.unwrap_or_else(|| "unresolved".to_owned()),
                    ));
                }
                ResolutionKind::Unsupported => {
                    self.unsupported.insert((
                        analysis.path.clone(),
                        resolution.target,
                        import.line,
                        resolution.reason.unwrap_or_else(|| "unsupported".to_owned()),
                    ));
                }
            }
        }
        self
    }

    pub fn add_failure(mut self, path: &str, message: &str) -> Self {
        self.parse_failures.insert((path.to_owned(), message.to_owned()));
        self
    }

    pub fn build(self, duration_ms: u64) -> DependencyGraph {
        let edges: Vec<DependencyEdge> = self
            .edges
            .into_iter()
            .map(|(from, to, specifier, kind, type_only, line, column)| DependencyEdge {
                from,
                to,
                specifier,
                kind,
                type_only,
                line,
                column,
            })
            .collect();

        let unresolved: Vec<UnresolvedImport> = self
            .unresolved
            .into_iter()
            .map(|(source, specifier, line, reason)| UnresolvedImport {
                source,
                specifier,
                line,
                reason,
            })
            .collect();

        let unsupported: Vec<UnsupportedReference> = self
            .unsupported
            .into_iter()
            .map(|(source, specifier, line, reason)| UnsupportedReference {
                source,
                specifier,
                line,
                reason,
            })
            .collect();

        let external: Vec<ExternalDependency> = self
            .external_importers
            .into_iter()
            .map(|(package, importers)| ExternalDependency {
                package,
                importers: importers.len(),
            })
            .collect();

        let parse_failures: Vec<ParseFailure> = self
            .parse_failures
            .into_iter()
            .map(|(path, message)| ParseFailure { path, message })
            .collect();

        let nodes: Vec<DependencyNode> = self.nodes.into_values().collect();
        let internal_edges = edges
            .iter()
            .filter(|edge| !edge.to.starts_with("external:"))
            .count();
        let node_count = nodes.len();
        let external_count = external.len();
        let unresolved_count = unresolved.len();
        let unsupported_count = unsupported.len();
        let parse_failure_count = parse_failures.len();
        let symbols: Vec<Symbol> = self
            .symbols
            .into_iter()
            .map(|(path, name, kind, line, column, exported)| Symbol {
                path,
                name,
                kind,
                line,
                column,
                exported,
            })
            .collect();
        let symbol_count = symbols.len();

        DependencyGraph {
            root: self.root,
            nodes,
            edges,
            unresolved,
            unsupported,
            external,
            parse_failures,
            symbols,
            summary: AnalysisSummary {
                files_analyzed: 0, // filled by the pipeline after build
                files_skipped: 0,
                nodes: node_count,
                internal_edges,
                external_dependencies: external_count,
                unresolved_imports: unresolved_count,
                unsupported_references: unsupported_count,
                parse_failures: parse_failure_count,
                symbols: symbol_count,
                analysis_duration_ms: duration_ms,
                truncated: self.truncated,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analysis::{Export, Import, Symbol};

    fn import(source: &str) -> Import {
        Import {
            source: source.to_owned(),
            names: vec!["x".to_owned()],
            line: 1,
            column: 1,
            kind: ImportKind::Named,
            type_only: false,
        }
    }

    fn analysis(path: &str, imports: Vec<Import>) -> FileAnalysis {
        FileAnalysis {
            path: path.to_owned(),
            language: "TypeScript".to_owned(),
            imports,
            exports: Vec::<Export>::new(),
            symbols: Vec::<Symbol>::new(),
            unsupported: Vec::new(),
            parse_failed: false,
            parse_error: None,
            truncated: false,
        }
    }

    #[test]
    fn deduplicates_nodes_and_edges_and_sorts_output() {
        let files = vec![crate::models::FileRecord {
            path: "src/b.ts".to_owned(),
            language: "TypeScript".to_owned(),
            size_bytes: 1,
        }];
        let resolver = Resolver::new(&files, None);
        let analysis = analysis(
            "src/a.ts",
            vec![import("./b"), import("./b"), import("react"), import("react")],
        );
        let graph = GraphBuilder::new("repo".to_owned(), GraphLimits { max_edges: 100 })
            .add_file(&analysis, &resolver)
            .build(1);

        assert_eq!(graph.nodes.len(), 3);
        assert_eq!(graph.edges.len(), 2);
        let ids: Vec<_> = graph.nodes.iter().map(|n| n.id.as_str()).collect();
        assert_eq!(ids, vec!["external:react", "src/a.ts", "src/b.ts"]);
        assert_eq!(graph.summary.internal_edges, 1);
        assert_eq!(graph.summary.external_dependencies, 1);
    }

    #[test]
    fn identical_inputs_produce_identical_json() {
        let files = vec![crate::models::FileRecord {
            path: "src/b.ts".to_owned(),
            language: "TypeScript".to_owned(),
            size_bytes: 1,
        }];
        let resolver = Resolver::new(&files, None);
        let a = analysis("src/a.ts", vec![import("./b"), import("z"), import("a")]);
        let first = GraphBuilder::new("repo".to_owned(), GraphLimits { max_edges: 100 })
            .add_file(&a, &resolver)
            .build(9);
        let second = GraphBuilder::new("repo".to_owned(), GraphLimits { max_edges: 100 })
            .add_file(&a, &resolver)
            .build(9);
        assert_eq!(serde_json::to_string(&first).unwrap(), serde_json::to_string(&second).unwrap());
    }

    #[test]
    fn edge_direction_is_importer_to_dependency() {
        let files = vec![crate::models::FileRecord {
            path: "src/b.ts".to_owned(),
            language: "TypeScript".to_owned(),
            size_bytes: 1,
        }];
        let resolver = Resolver::new(&files, None);
        let graph = GraphBuilder::new("repo".to_owned(), GraphLimits { max_edges: 10 })
            .add_file(&analysis("src/a.ts", vec![import("./b")]), &resolver)
            .build(0);
        assert_eq!(graph.edges[0].from, "src/a.ts");
        assert_eq!(graph.edges[0].to, "src/b.ts");
    }
}

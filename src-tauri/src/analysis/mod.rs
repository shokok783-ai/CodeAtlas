//! Layer 4: Static Analysis Engine.
//!
//! Syntax-aware extraction of imports, exports and symbols for TypeScript,
//! TSX, JavaScript and JSX. Parsing is powered by tree-sitter (Gate 0 verified).
//! This module never executes source code and never reads files itself — the
//! analysis pipeline supplies source text that the scanner has already bounded.

mod engine;
mod parser;

pub use engine::{AnalysisEngine, AnalysisOptions};

use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::models::FileRecord;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SymbolKind {
    Function,
    Class,
    Interface,
    /// TypeScript `type X = ...` alias. Kept as `type` for contract stability.
    Type,
    Enum,
    Variable,
    Module,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Symbol {
    /// Root-relative path of the source file.
    pub path: String,
    pub name: String,
    pub kind: SymbolKind,
    pub line: u32,
    pub column: u32,
    pub exported: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ImportKind {
    Default,
    Named,
    Namespace,
    SideEffect,
    Reexport,
    Dynamic,
    /// CommonJS `require(...)`. Detected syntactically, never executed.
    Require,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Import {
    /// Module specifier exactly as written in the source.
    pub source: String,
    pub names: Vec<String>,
    pub line: u32,
    pub column: u32,
    pub kind: ImportKind,
    pub type_only: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExportKind {
    Named,
    Default,
    Reexport,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Export {
    pub name: String,
    pub kind: ExportKind,
    pub line: u32,
}

/// A dependency reference that cannot be resolved statically, e.g.
/// `import(moduleName)` or `require(pathFromVariable)`. Recorded, never executed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UnsupportedReference {
    pub expression: String,
    pub line: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FileAnalysis {
    pub path: String,
    pub language: String,
    pub imports: Vec<Import>,
    pub exports: Vec<Export>,
    pub symbols: Vec<Symbol>,
    pub unsupported: Vec<UnsupportedReference>,
    /// True when the grammar reported syntax errors. Extracted facts are
    /// partial but still usable; the failure is reported, never hidden.
    pub parse_failed: bool,
    pub parse_error: Option<String>,
    /// True when extraction hit the per-file work cap.
    pub truncated: bool,
}

/// Replaceable analysis engine. Implementations must be pure: given a file and
/// its source text they return facts, with no side effects and no execution.
pub trait StaticAnalyzer: Send + Sync {
    /// Human-readable engine identifier, reserved for diagnostics/reporting.
    #[allow(dead_code)]
    fn name(&self) -> &'static str;
    fn supports(&self, language: &str) -> bool;
    fn analyze(&self, file: &FileRecord, source: &str) -> Result<FileAnalysis, AppError>;
}

/// Registry of analyzers. Adding a language means adding one implementation
/// here; the graph engine and UI contracts stay unchanged.
pub struct AnalyzerRegistry {
    analyzers: Vec<Box<dyn StaticAnalyzer>>,
}

impl Default for AnalyzerRegistry {
    fn default() -> Self {
        Self {
            analyzers: vec![Box::new(parser::TreeSitterAnalyzer::new())],
        }
    }
}

impl AnalyzerRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn analyzer_for(&self, language: &str) -> Option<&dyn StaticAnalyzer> {
        self.analyzers
            .iter()
            .find(|analyzer| analyzer.supports(language))
            .map(Box::as_ref)
    }

    pub fn analyze(&self, file: &FileRecord, source: &str) -> Result<FileAnalysis, AppError> {
        match self.analyzer_for(&file.language) {
            Some(analyzer) => analyzer.analyze(file, source),
            None => Ok(FileAnalysis {
                path: file.path.clone(),
                language: file.language.clone(),
                imports: Vec::new(),
                exports: Vec::new(),
                symbols: Vec::new(),
                unsupported: Vec::new(),
                parse_failed: false,
                parse_error: None,
                truncated: false,
            }),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contracts_serialize_with_camel_case_keys() {
        let symbol = Symbol {
            path: "src/main.ts".to_owned(),
            name: "main".to_owned(),
            kind: SymbolKind::Function,
            line: 1,
            column: 0,
            exported: true,
        };
        let json = serde_json::to_string(&symbol).expect("serialize");
        assert!(json.contains("\"kind\":\"function\""));
        assert!(json.contains("\"line\":1"));
        assert!(json.contains("\"typeOnly\"") == false);
        assert!(json.contains("\"exported\":true"));
    }

    #[test]
    fn registry_supports_only_js_family() {
        let registry = AnalyzerRegistry::new();
        assert!(registry.analyzer_for("TypeScript").is_some());
        assert!(registry.analyzer_for("TSX").is_some());
        assert!(registry.analyzer_for("JavaScript").is_some());
        assert!(registry.analyzer_for("JSX").is_some());
        assert!(registry.analyzer_for("Python").is_none());
    }

    #[test]
    fn unsupported_languages_return_empty_facts() {
        let registry = AnalyzerRegistry::new();
        let file = FileRecord {
            path: "main.py".to_owned(),
            language: "Python".to_owned(),
            size_bytes: 1,
        };
        let analysis = registry.analyze(&file, "print('x')").expect("analyze");
        assert!(analysis.imports.is_empty());
        assert!(!analysis.parse_failed);
    }
}

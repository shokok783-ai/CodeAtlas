//! Tree-sitter backed parser for the JavaScript/TypeScript family.
//!
//! Extraction is syntax-driven: node kinds and named fields from the grammar,
//! never regular expressions over raw text. The grammar's anonymous `type`
//! token is inspected only to classify type-only imports.

use tree_sitter::{Node, Parser, Tree};

use super::{
    Export, ExportKind, FileAnalysis, Import, ImportKind, StaticAnalyzer, Symbol, SymbolKind,
    UnsupportedReference,
};
use crate::error::AppError;
use crate::models::FileRecord;

/// Bound per-file work. Files are already size-limited by the scanner; this
/// additional cap protects against pathological node counts inside a small file.
const MAX_FACTS_PER_FILE: usize = 2_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Grammar {
    TypeScript,
    Tsx,
    JavaScript,
}

pub struct TreeSitterAnalyzer {
    /// Constant describing the analyzer; languages are selected per file.
    _name: &'static str,
}

impl Default for TreeSitterAnalyzer {
    fn default() -> Self {
        Self::new()
    }
}

impl TreeSitterAnalyzer {
    pub fn new() -> Self {
        Self { _name: "tree-sitter 0.27.2" }
    }

    fn grammar_for(language: &str) -> Option<Grammar> {
        match language {
            "TypeScript" => Some(Grammar::TypeScript),
            "TSX" => Some(Grammar::Tsx),
            "JavaScript" | "JSX" => Some(Grammar::JavaScript),
            _ => None,
        }
    }

    fn language(grammar: Grammar) -> tree_sitter::Language {
        match grammar {
            Grammar::TypeScript => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
            Grammar::Tsx => tree_sitter_typescript::LANGUAGE_TSX.into(),
            Grammar::JavaScript => tree_sitter_javascript::LANGUAGE.into(),
        }
    }
}

impl StaticAnalyzer for TreeSitterAnalyzer {
    fn name(&self) -> &'static str {
        "tree-sitter 0.27.2 (typescript 0.23.2 / javascript 0.25.0)"
    }

    fn supports(&self, language: &str) -> bool {
        Self::grammar_for(language).is_some()
    }

    fn analyze(&self, file: &FileRecord, source: &str) -> Result<FileAnalysis, AppError> {
        let grammar = match Self::grammar_for(&file.language) {
            Some(grammar) => grammar,
            None => return Err(AppError::Scan(format!("unsupported language: {}", file.language))),
        };

        let mut parser = Parser::new();
        parser
            .set_language(&Self::language(grammar))
            .map_err(|error| AppError::Scan(format!("parser setup failed: {error}")))?;

        let tree = match parser.parse(source, None) {
            Some(tree) => tree,
            None => {
                return Ok(FileAnalysis {
                    path: file.path.clone(),
                    language: file.language.clone(),
                    imports: Vec::new(),
                    exports: Vec::new(),
                    symbols: Vec::new(),
                    unsupported: Vec::new(),
                    parse_failed: true,
                    parse_error: Some("parser could not produce a syntax tree".to_owned()),
                    truncated: false,
                })
            }
        };

        let mut context = ExtractContext::new(file.path.clone(), file.language.clone());
        context.walk(tree.root_node(), source);
        Ok(context.finish(&tree))
    }
}

struct ExtractContext {
    path: String,
    language: String,
    imports: Vec<Import>,
    exports: Vec<Export>,
    symbols: Vec<Symbol>,
    unsupported: Vec<UnsupportedReference>,
    exported_names: std::collections::BTreeSet<String>,
    truncated: bool,
    facts: usize,
}

impl ExtractContext {
    fn new(path: String, language: String) -> Self {
        Self {
            path,
            language,
            imports: Vec::new(),
            exports: Vec::new(),
            symbols: Vec::new(),
            unsupported: Vec::new(),
            exported_names: std::collections::BTreeSet::new(),
            truncated: false,
            facts: 0,
        }
    }

    fn next(&mut self) -> bool {
        if self.facts >= MAX_FACTS_PER_FILE {
            self.truncated = true;
            false
        } else {
            self.facts += 1;
            true
        }
    }

    fn finish(mut self, tree: &Tree) -> FileAnalysis {
        for symbol in &mut self.symbols {
            if self.exported_names.contains(&symbol.name) {
                symbol.exported = true;
            }
        }
        self.symbols.sort_by(|a, b| {
            (a.line, a.column, &a.name, a.kind as i32).cmp(&(b.line, b.column, &b.name, b.kind as i32))
        });
        self.imports.sort_by(|a, b| (a.line, a.column, &a.source).cmp(&(b.line, b.column, &b.source)));
        self.exports.sort_by(|a, b| (a.line, &a.name).cmp(&(b.line, &b.name)));
        self.unsupported.sort_by(|a, b| (a.line, &a.expression).cmp(&(b.line, &b.expression)));

        let parse_error = find_first_error(tree.root_node()).map(|(line, kind)| {
            format!("grammar reported {kind} at line {}", line + 1)
        });

        FileAnalysis {
            path: self.path,
            language: self.language,
            imports: self.imports,
            exports: self.exports,
            symbols: self.symbols,
            unsupported: self.unsupported,
            parse_failed: parse_error.is_some(),
            parse_error,
            truncated: self.truncated,
        }
    }

    fn walk(&mut self, node: Node<'_>, source: &str) {
        if self.truncated {
            return;
        }
        match node.kind() {
            "import_statement" => self.parse_import(node, source),
            "export_statement" => self.parse_export(node, source),
            "call_expression" => self.parse_call(node, source),
            "function_declaration" | "generator_function_declaration" | "class_declaration"
            | "interface_declaration" | "type_alias_declaration" | "enum_declaration" => {
                self.parse_symbol(node, source)
            }
            "lexical_declaration" | "variable_declaration" => self.parse_variables(node, source),
            _ => {}
        }

        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            self.walk(child, source);
            if self.truncated {
                break;
            }
        }
    }

    fn parse_import(&mut self, node: Node<'_>, source: &str) {
        let source_node = match node.child_by_field_name("source") {
            Some(node) => node,
            None => return,
        };
        let specifier = match string_value(source_node, source) {
            Some(value) => value,
            None => return,
        };
        if !self.next() {
            return;
        }

        let clause = find_child(node, "import_clause");
        let (kind, mut names) = if let Some(ns) = clause.and_then(|c| find_child(c, "namespace_import")) {
            let name = ns
                .child_by_field_name("name")
                .map(|n| text(n, source))
                .unwrap_or_else(|| "*".to_owned());
            (ImportKind::Namespace, vec![name])
        } else if let Some(named) = clause.and_then(|c| find_child(c, "named_imports")) {
            let names = collect_specifier_names(named, source);
            (ImportKind::Named, names)
        } else if let Some(clause) = clause {
            if let Some(identifier) = first_named_child_of_kind(clause, "identifier") {
                (ImportKind::Default, vec![text(identifier, source)])
            } else {
                (ImportKind::SideEffect, Vec::new())
            }
        } else {
            (ImportKind::SideEffect, Vec::new())
        };

        if names.is_empty() && kind != ImportKind::SideEffect {
            names.push("*".to_owned());
        }

        self.imports.push(Import {
            source: specifier,
            names,
            line: node.start_position().row as u32 + 1,
            column: node.start_position().column as u32 + 1,
            kind,
            type_only: has_anonymous_child(node, "type")
                || clause
                    .and_then(|c| find_child(c, "named_imports"))
                    .is_some_and(|n| all_specifiers_type_only(n, source)),
        });
    }

    fn parse_export(&mut self, node: Node<'_>, source: &str) {
        if let Some(source_node) = node.child_by_field_name("source") {
            let specifier = match string_value(source_node, source) {
                Some(value) => value,
                None => return,
            };
            let names = match find_child(node, "export_clause") {
                Some(clause) => collect_export_names(clause, source),
                None => vec!["*".to_owned()],
            };
            if self.next() {
                self.imports.push(Import {
                    source: specifier,
                    names: names.clone(),
                    line: node.start_position().row as u32 + 1,
                    column: node.start_position().column as u32 + 1,
                    kind: ImportKind::Reexport,
                    type_only: has_anonymous_child(node, "type"),
                });
            }
            for name in names {
                self.exported_names.insert(name);
            }
            return;
        }

        // `export { C };` without a `from` clause: mark locally declared
        // symbols as exported even though the declaration appears elsewhere.
        if let Some(clause) = find_child(node, "export_clause") {
            let names = collect_export_names(clause, source);
            if self.next() {
                for name in &names {
                    self.exports.push(Export {
                        name: name.clone(),
                        kind: ExportKind::Named,
                        line: node.start_position().row as u32 + 1,
                    });
                }
            }
            for name in names {
                self.exported_names.insert(name);
            }
            return;
        }

        let is_default = has_anonymous_child(node, "default");
        let declaration = match node.child_by_field_name("declaration") {
            Some(declaration) => declaration,
            None => return,
        };

        let mut names = Vec::new();
        if matches!(declaration.kind(), "lexical_declaration" | "variable_declaration") {
            let mut cursor = declaration.walk();
            for declarator in declaration.named_children(&mut cursor) {
                if declarator.kind() == "variable_declarator" {
                    if let Some(name) = declarator.child_by_field_name("name") {
                        if name.kind() == "identifier" {
                            names.push(text(name, source));
                        }
                    }
                }
            }
        } else if let Some(name) = declaration.child_by_field_name("name") {
            names.push(text(name, source));
        }

        if names.is_empty() && is_default {
            names.push("default".to_owned());
        }
        for name in &names {
            if self.next() {
                self.exports.push(Export {
                    name: name.clone(),
                    kind: if is_default { ExportKind::Default } else { ExportKind::Named },
                    line: node.start_position().row as u32 + 1,
                });
            }
            self.exported_names.insert(name.clone());
        }
    }

    fn parse_call(&mut self, node: Node<'_>, source: &str) {
        let function = match node.child_by_field_name("function") {
            Some(function) => function,
            None => return,
        };
        let kind = if function.kind() == "import" {
            ImportKind::Dynamic
        } else if function.kind() == "identifier" && text(function, source) == "require" {
            ImportKind::Require
        } else {
            return;
        };

        let arguments = match node.child_by_field_name("arguments") {
            Some(arguments) => arguments,
            None => return,
        };
        let argument = arguments.named_child(0);
        let expression = argument.map(|a| text(a, source)).unwrap_or_default();
        let line = node.start_position().row as u32 + 1;

        match argument.and_then(|a| string_value(a, source)) {
            Some(specifier) => {
                if self.next() {
                    self.imports.push(Import {
                        source: specifier,
                        names: Vec::new(),
                        line,
                        column: node.start_position().column as u32 + 1,
                        kind,
                        type_only: false,
                    });
                }
            }
            None => {
                if self.next() {
                    self.unsupported.push(UnsupportedReference { expression, line });
                }
            }
        }
    }

    fn parse_symbol(&mut self, node: Node<'_>, source: &str) {
        let name = match node.child_by_field_name("name") {
            Some(name) => name,
            None => return,
        };
        if name.kind() == "abstract_class_declaration" {
            return;
        }
        let kind = match node.kind() {
            "class_declaration" => SymbolKind::Class,
            "interface_declaration" => SymbolKind::Interface,
            "type_alias_declaration" => SymbolKind::Type,
            "enum_declaration" => SymbolKind::Enum,
            _ => SymbolKind::Function,
        };
        self.push_symbol(node, name, kind, source);
    }

    fn parse_variables(&mut self, node: Node<'_>, source: &str) {
        let mut cursor = node.walk();
        for declarator in node.named_children(&mut cursor) {
            if declarator.kind() != "variable_declarator" {
                continue;
            }
            if let Some(name) = declarator.child_by_field_name("name") {
                // Only simple identifiers are statically identifiable.
                if name.kind() == "identifier" {
                    self.push_symbol(declarator, name, SymbolKind::Variable, source);
                }
            }
        }
    }

    fn push_symbol(&mut self, node: Node<'_>, name: Node<'_>, kind: SymbolKind, source: &str) {
        if !self.next() {
            return;
        }
        let exported = node
            .parent()
            .is_some_and(|parent| parent.kind() == "export_statement");
        self.symbols.push(Symbol {
            path: self.path.clone(),
            name: text(name, source),
            kind,
            line: node.start_position().row as u32 + 1,
            column: node.start_position().column as u32 + 1,
            exported,
        });
    }
}

fn text(node: Node<'_>, source: &str) -> String {
    node.utf8_text(source.as_bytes())
        .unwrap_or_default()
        .to_owned()
}

fn string_value(node: Node<'_>, source: &str) -> Option<String> {
    if !matches!(node.kind(), "string" | "template_string") {
        return None;
    }
    let mut cursor = node.walk();
    let fragments: Vec<String> = node
        .children(&mut cursor)
        .filter(|child| matches!(child.kind(), "string_fragment" | "template_string_fragment"))
        .map(|child| text(child, source))
        .collect();
    // A template with substitutions has non-string children; do not guess.
    if node.kind() == "template_string" {
        let mut cursor = node.walk();
        let has_substitution = node
            .children(&mut cursor)
            .any(|child| !matches!(child.kind(), "template_string_fragment" | "`" | "${" | "}" | "$"));
        if has_substitution {
            return None;
        }
    }
    if fragments.is_empty() {
        return None;
    }
    Some(fragments.join(""))
}

fn find_child<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
    let mut cursor = node.walk();
    node.children(&mut cursor).find(|child| child.kind() == kind)
}

fn first_named_child_of_kind<'a>(node: Node<'a>, kind: &str) -> Option<Node<'a>> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor).find(|child| child.kind() == kind)
}

fn has_anonymous_child(node: Node<'_>, kind: &str) -> bool {
    let mut cursor = node.walk();
    node.children(&mut cursor).any(|child| child.kind() == kind && !child.is_named())
}

fn collect_specifier_names(node: Node<'_>, source: &str) -> Vec<String> {
    let mut cursor = node.walk();
    let mut names = Vec::new();
    for specifier in node.named_children(&mut cursor) {
        if specifier.kind() != "import_specifier" {
            continue;
        }
        let name = specifier
            .child_by_field_name("alias")
            .or_else(|| specifier.child_by_field_name("name"));
        if let Some(name) = name {
            let value = text(name, source);
            if !value.is_empty() {
                names.push(value);
            }
        }
    }
    names
}

fn all_specifiers_type_only(node: Node<'_>, _source: &str) -> bool {
    let mut cursor = node.walk();
    let mut seen = false;
    for specifier in node.named_children(&mut cursor) {
        if specifier.kind() == "import_specifier" {
            seen = true;
            if !has_anonymous_child(specifier, "type") {
                return false;
            }
        }
    }
    seen
}

fn collect_export_names(node: Node<'_>, source: &str) -> Vec<String> {
    let mut cursor = node.walk();
    let mut names = Vec::new();
    for specifier in node.named_children(&mut cursor) {
        if specifier.kind() != "export_specifier" {
            continue;
        }
        let name = specifier
            .child_by_field_name("alias")
            .or_else(|| specifier.child_by_field_name("name"));
        if let Some(name) = name {
            names.push(text(name, source));
        }
    }
    names
}

fn find_first_error(node: Node<'_>) -> Option<(usize, String)> {
    if matches!(node.kind(), "ERROR" | "MISSING") {
        return Some((node.start_position().row, node.kind().to_owned()));
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        if let Some(found) = find_first_error(child) {
            return Some(found);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::FileRecord;

    fn analyse(language: &str, source: &str) -> FileAnalysis {
        let analyzer = TreeSitterAnalyzer::new();
        analyzer
            .analyze(
                &FileRecord {
                    path: "src/sample.ts".to_owned(),
                    language: language.to_owned(),
                    size_bytes: source.len() as u64,
                },
                source,
            )
            .expect("analyze")
    }

    #[test]
    fn extracts_named_default_namespace_and_side_effect_imports() {
        let result = analyse(
            "TypeScript",
            "import d from 'default-pkg';\nimport { a, b as c } from './named';\nimport * as ns from 'ns-pkg';\nimport './setup';\n",
        );
        assert_eq!(result.imports.len(), 4);
        assert_eq!(result.imports[0].kind, ImportKind::Default);
        assert_eq!(result.imports[0].names, vec!["d"]);
        assert_eq!(result.imports[1].kind, ImportKind::Named);
        assert_eq!(result.imports[1].names, vec!["a", "c"]);
        assert_eq!(result.imports[2].kind, ImportKind::Namespace);
        assert_eq!(result.imports[3].kind, ImportKind::SideEffect);
        assert!(!result.parse_failed);
    }

    #[test]
    fn extracts_type_only_and_inline_type_imports() {
        let result = analyse(
            "TypeScript",
            "import type { T } from 'types-pkg';\nimport { type U, v } from './mixed';\n",
        );
        assert_eq!(result.imports.len(), 2);
        assert!(result.imports[0].type_only);
        assert!(!result.imports[1].type_only);
        assert_eq!(result.imports[0].names, vec!["T"]);
    }

    #[test]
    fn extracts_reexports_and_dynamic_imports() {
        let result = analyse(
            "TypeScript",
            "export { a as b } from './chain';\nexport * from './all';\nconst m = import('./lazy');\nconst r = require('legacy');\nconst bad = import(moduleName);\n",
        );
        let reexports: Vec<_> = result.imports.iter().filter(|i| i.kind == ImportKind::Reexport).collect();
        assert_eq!(reexports.len(), 2);
        assert_eq!(reexports[0].source, "./chain");
        assert_eq!(reexports[0].names, vec!["b"]);
        assert_eq!(reexports[1].names, vec!["*"]);
        assert!(result.imports.iter().any(|i| i.kind == ImportKind::Dynamic && i.source == "./lazy"));
        assert!(result.imports.iter().any(|i| i.kind == ImportKind::Require && i.source == "legacy"));
        assert_eq!(result.unsupported.len(), 1);
        assert_eq!(result.unsupported[0].expression, "moduleName");
    }

    #[test]
    fn extracts_symbols_with_export_status_and_lines() {
        let result = analyse(
            "TypeScript",
            "export function f() {}\nclass C {}\ninterface I { x: number }\ntype T = string;\nenum E { A }\nconst v = 1;\nexport { C };\nexport default function d() {}\n",
        );
        let find = |name: &str| result.symbols.iter().find(|s| s.name == name).expect(name);
        assert_eq!(find("f").kind, SymbolKind::Function);
        assert!(find("f").exported);
        assert_eq!(find("f").line, 1);
        assert_eq!(find("C").kind, SymbolKind::Class);
        assert!(find("C").exported);
        assert_eq!(find("I").kind, SymbolKind::Interface);
        assert_eq!(find("T").kind, SymbolKind::Type);
        assert_eq!(find("E").kind, SymbolKind::Enum);
        assert_eq!(find("v").kind, SymbolKind::Variable);
        assert!(find("d").exported);
        assert!(result.exports.iter().any(|e| e.name == "d" && e.kind == ExportKind::Default));
    }

    #[test]
    fn tsx_and_jsx_are_supported() {
        let result = analyse("TSX", "import { X } from './x';\nexport const A = () => <X />;\n");
        assert_eq!(result.imports.len(), 1);
        assert!(result.symbols.iter().any(|s| s.name == "A"));
        let jsx = analyse("JSX", "import Y from 'y';\nexport const B = <Y />;\n");
        assert_eq!(jsx.imports.len(), 1);
        assert!(!jsx.parse_failed);
    }

    #[test]
    fn malformed_source_is_reported_but_facts_are_kept() {
        let result = analyse("TypeScript", "import { a } from './a';\nfunction broken( {\n");
        assert!(result.parse_failed);
        assert!(result.parse_error.is_some());
        assert_eq!(result.imports.len(), 1);
    }

    #[test]
    fn output_is_deterministic() {
        let source = "import b from 'b';\nimport a from 'a';\nconst z = 1; const y = 2;\n";
        let first = analyse("JavaScript", source);
        let second = analyse("JavaScript", source);
        assert_eq!(first, second);
    }
}

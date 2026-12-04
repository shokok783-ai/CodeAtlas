//! Gate 0 spike: prove the exact tree-sitter core + TS/JS grammar versions
//! compile together and parse representative source without a parse error.
//! This crate is intentionally separate from the application.

#[cfg(test)]
mod tests {
    use tree_sitter::{Language, Parser};

    #[test]
    fn typescript_grammar_parses_with_core_0_27_2() {
        let language: Language = tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into();
        let mut parser = Parser::new();
        parser.set_language(&language).expect("set TS language");
        let source = "import type { Foo } from './foo';\ninterface Bar { x: number }\nexport default function f(): Bar { return { x: 1 }; }\n";
        let tree = parser.parse(source, None).expect("parse TypeScript");
        assert!(!tree.root_node().has_error(), "{}", tree.root_node().to_sexp());
    }

    #[test]
    fn jsx_grammar_parses_with_core_0_27_2() {
        let language: Language = tree_sitter_typescript::LANGUAGE_TSX.into();
        let mut parser = Parser::new();
        parser.set_language(&language).expect("set TSX language");
        let tree = parser
            .parse("export const A = () => <div className=\"x\">hi</div>;", None)
            .expect("parse TSX");
        assert!(!tree.root_node().has_error(), "{}", tree.root_node().to_sexp());
    }

    #[test]
    fn javascript_grammar_parses_with_core_0_27_2() {
        let language: Language = tree_sitter_javascript::LANGUAGE.into();
        let mut parser = Parser::new();
        parser.set_language(&language).expect("set JS language");
        let tree = parser
            .parse("import * as ns from 'pkg'; export const x = ns.value;", None)
            .expect("parse JavaScript");
        assert!(!tree.root_node().has_error(), "{}", tree.root_node().to_sexp());
    }
}

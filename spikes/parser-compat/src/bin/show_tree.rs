//! Development utility: `cargo run --bin show_tree -- ts < file.ts`
//! Prints the parse tree so queries can be written against real node shapes.
//! Add `detail` as the mode to include anonymous tokens and source text.

use std::io::Read;

fn dump(node: tree_sitter::Node<'_>, source: &str, depth: usize, detail: bool) {
    let indent = "  ".repeat(depth);
    let text = node.utf8_text(source.as_bytes()).unwrap_or("<invalid utf8>");
    let preview = text.lines().next().unwrap_or("").chars().take(50).collect::<String>();
    if detail {
        println!("{indent}{} named={} [{}] {:?}", node.kind(), node.is_named(), node.start_position().row + 1, preview);
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        dump(child, source, depth + 1, detail);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args.get(1).map(String::as_str).unwrap_or("js");
    let detail = mode == "detail";
    let language: tree_sitter::Language = match args.get(2).map(String::as_str).unwrap_or(mode) {
        "ts" => tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
        "tsx" => tree_sitter_typescript::LANGUAGE_TSX.into(),
        _ => tree_sitter_javascript::LANGUAGE.into(),
    };

    let mut source = String::new();
    std::io::stdin().read_to_string(&mut source).expect("read stdin");

    let mut parser = tree_sitter::Parser::new();
    parser.set_language(&language).expect("set language");
    let tree = parser.parse(&source, None).expect("parse");
    if detail {
        dump(tree.root_node(), &source, 0, true);
    } else {
        println!("{}", tree.root_node().to_sexp());
    }
}

//! Layer 3: Language Detection Engine.
//!
//! Mission 001 uses a deterministic extension/filename map. This is not a
//! heuristic "linguist" model: it never reads file contents and never guesses.
//! A pluggable detector trait can replace this engine without changing callers.

use std::path::Path;

/// Detect a language label from a file name only. No file content is read.
pub fn detect(path: &Path) -> &'static str {
    let file_name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();

    match file_name.to_ascii_lowercase().as_str() {
        "dockerfile" => return "Dockerfile",
        "makefile" | "gnumakefile" => return "Makefile",
        "cmakelists.txt" => return "CMake",
        "justfile" => return "Just",
        _ => {}
    }

    let extension = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    match extension.as_str() {
        "rs" => "Rust",
        "ts" => "TypeScript",
        "tsx" => "TSX",
        "js" | "mjs" | "cjs" => "JavaScript",
        "jsx" => "JSX",
        "py" | "pyi" => "Python",
        "go" => "Go",
        "java" => "Java",
        "kt" | "kts" => "Kotlin",
        "scala" => "Scala",
        "cs" => "C#",
        "c" => "C",
        "h" => "C/C++ Header",
        "cpp" | "cc" | "cxx" | "hpp" | "hh" | "hxx" => "C++",
        "rb" => "Ruby",
        "php" => "PHP",
        "swift" => "Swift",
        "dart" => "Dart",
        "lua" => "Lua",
        "r" => "R",
        "jl" => "Julia",
        "ex" | "exs" => "Elixir",
        "hs" => "Haskell",
        "zig" => "Zig",
        "sh" | "bash" | "zsh" => "Shell",
        "ps1" => "PowerShell",
        "sql" => "SQL",
        "proto" => "Protobuf",
        "graphql" | "gql" => "GraphQL",
        "html" | "htm" => "HTML",
        "css" => "CSS",
        "scss" | "sass" => "SCSS",
        "less" => "Less",
        "json" | "jsonc" => "JSON",
        "yaml" | "yml" => "YAML",
        "toml" => "TOML",
        "ini" | "cfg" => "INI",
        "md" | "mdx" => "Markdown",
        "rst" => "ReStructuredText",
        "xml" => "XML",
        "vue" => "Vue",
        "svelte" => "Svelte",
        "tf" | "tfvars" => "Terraform",
        "nix" => "Nix",
        "sol" => "Solidity",
        _ => "Unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn maps_common_extensions() {
        assert_eq!(detect(Path::new("src/main.rs")), "Rust");
        assert_eq!(detect(Path::new("src/App.tsx")), "TSX");
        assert_eq!(detect(Path::new("app.py")), "Python");
        assert_eq!(detect(Path::new("go.mod")), "Unknown");
    }

    #[test]
    fn maps_special_filenames_and_is_case_insensitive() {
        assert_eq!(detect(Path::new("Dockerfile")), "Dockerfile");
        assert_eq!(detect(Path::new("makefile")), "Makefile");
        assert_eq!(detect(Path::new("CMakeLists.txt")), "CMake");
        assert_eq!(detect(Path::new("README.MD")), "Markdown");
    }

    #[test]
    fn never_panics_on_empty_or_odd_names() {
        assert_eq!(detect(Path::new("")), "Unknown");
        assert_eq!(detect(Path::new(".env.local")), "Unknown");
    }
}

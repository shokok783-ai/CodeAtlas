# Parser Compatibility (Gate 0)

This record closes Mission 002's Gate 0: before any parser dependency was added to the application, the tree-sitter core and grammar versions were checked against crates.io metadata and proven to compile and parse together in an isolated spike. All statements here apply to the exact versions named below, not to tree-sitter generally.

## Exact versions and crates.io metadata

The M001 `src-tauri/Cargo.toml` had **no parser dependency**. Versions were queried from the crates.io APIs before selection.

| Crate | Version adopted | Declared requirements (crates.io) | Role |
| --- | --- | --- | --- |
| `tree-sitter` | `=0.27.2` | `tree-sitter-language` ^0.1.9 | Core parser runtime |
| `tree-sitter-typescript` | `=0.23.2` | `tree-sitter-language` ^0.1, `cc` ^1.1 | TypeScript and TSX grammars |
| `tree-sitter-javascript` | `=0.25.0` | `tree-sitter-language` ^0.1, `cc` ^1.2 | JavaScript and JSX grammar |

The `tree-sitter-language` ranges (^0.1.9 vs ^0.1) and the `cc` ranges (^1.1 vs ^1.2) are semver-compatible. Compatibility was still treated as unproven until the spike passed; it was not inferred from metadata alone.

## Compatibility matrix

| Component | Version pinned in the app | Language runtime requirement | Native build requirement | Spike result | Notes |
| --- | --- | --- | --- | --- | --- |
| `tree-sitter` core | `=0.27.2` | `tree-sitter-language` ^0.1.9 | — | Compile + runtime OK with both grammars | No parser timeout API (see below) |
| `tree-sitter-typescript` (TS + TSX) | `=0.23.2` | `tree-sitter-language` ^0.1 | `cc` ^1.1 | TypeScript and TSX snippets parsed with no grammar errors | Last published 2024-11-11; stale but ABI-compatible |
| `tree-sitter-javascript` (JS + JSX) | `=0.25.0` | `tree-sitter-language` ^0.1 | `cc` ^1.2 | JavaScript snippet parsed with no grammar errors | JSX uses the JavaScript grammar |
| `tree-sitter-python` / `-rust` / `-go` | Not adopted | Not checked in this spike | — | Not tested | Explicitly out of scope for M002 (proposals only) |

No tree-sitter core upgrade or downgrade was performed on an existing tree: this was a first adoption. Only the three pinned crates above entered `src-tauri/Cargo.toml`.

## Spike procedure

The spike lives at `spikes/parser-compat/` and is independent of the application build. Its `Cargo.toml` pins the exact same versions (`=0.27.2`, `=0.23.2`, `=0.25.0`) so a transitive upgrade cannot alter the result.

```powershell
$env:CARGO_TARGET_DIR=(Resolve-Path 'src-tauri/target').Path
cargo test --manifest-path spikes/parser-compat/Cargo.toml
```

The spike also includes a `show_tree` helper binary that prints parse trees. It was used to derive the node shapes documented below rather than guessing them.

**Result:** 3/3 spike tests passed — TypeScript, TSX, and JavaScript snippets parsed with no grammar errors. (These are spike tests, separate from the application test suite.)

## Decision and ABI risk

Exact pins (`=`) were adopted in `src-tauri/Cargo.toml` so a transitive upgrade cannot silently break the ABI between core and grammars. The parser dependency was not added to the M001 app until the spike passed.

- `tree-sitter-typescript` 0.23.2 was last published **2024-11-11**. It is stale but ABI-compatible with core 0.27.2 at these pins. If a newer grammar becomes necessary, re-run the spike and update the node-shape notes and this matrix before adopting it.
- Any change to the core or a grammar version must repeat the compile-time + runtime spike with the new exact pins.

## Node shapes observed at these pins

These shapes come from `show_tree` output at the pinned grammar versions; they are grammar-version-specific.

- `import_statement` → `import_clause` → `named_imports` / `namespace_import` / `identifier`. A bare clause means a side-effect import.
- Type-only imports carry an anonymous `type` token at the statement level (`import type { T } ...`) or at the specifier level (`import { type U, v } ...`).
- `export_statement` with a `source` field is a re-export (named re-export or `export *`).
- `call_expression` whose `function` is the `import` keyword is a dynamic import; whose `function` is an `identifier` named `require` is a CommonJS reference.
- Static string values are read from `string` / `template_string` nodes; template substitutions make the argument non-literal and therefore unsupported.

Only these node kinds and fields are used for extraction; regular expressions are not the primary extraction method. See [STATIC_ANALYSIS.md](STATIC_ANALYSIS.md) and ADR-009.

## Why there is no parser timeout

`tree-sitter` 0.27.2 has **no parser timeout API** (verified in the crate source). Bounded work is therefore enforced around the parser instead:

- the scanner's file-size cap;
- `maxSourceBytes` (default 1,000,000 bytes);
- `maxFiles` (default 5,000);
- `maxEdges` (default 100,000);
- `MAX_FACTS_PER_FILE = 2,000` extraction nodes per file.

Caller-supplied limits are clamped in Rust. See ADR-011 and [STATIC_ANALYSIS.md](STATIC_ANALYSIS.md) for the full bound and failure policy.

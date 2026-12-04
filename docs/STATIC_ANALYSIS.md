# Static Analysis

Mission 002 adds real, bounded static analysis to the Mission 001 foundation. It reads local source files, extracts syntax facts with tree-sitter, resolves import specifiers against the scan inventory, and assembles a deterministic dependency graph. Nothing is executed, uploaded, or written back. Mission 003 consumes that graph in two ways: an interactive rendered graph and an optional local cache (see [Downstream consumers](#downstream-consumers-interactive-graph-and-optional-cache) below). For layer responsibilities see [ARCHITECTURE.md](../ARCHITECTURE.md); for grammar/version proof see [PARSER_COMPATIBILITY.md](PARSER_COMPATIBILITY.md); for rationale see [DECISIONS.md](DECISIONS.md) (ADR-008 through ADR-011, plus ADR-012/ADR-013 for M003).

## Architecture

New Rust modules, with the M001 scanner and language modules unchanged:

| Module | Responsibility |
| --- | --- |
| `src-tauri/src/analysis/mod.rs` | `StaticAnalyzer` trait, `AnalyzerRegistry`, and per-file fact contracts (`FileAnalysis`, `Import`, `Export`, `Symbol`, `UnsupportedReference`) |
| `src-tauri/src/analysis/parser.rs` | Tree-sitter parsing and syntax-aware fact extraction for the JS/TS family; per-file extraction cap |
| `src-tauri/src/analysis/engine.rs` | Bounded reads, tsconfig loading, pipeline orchestration, default/hard limits |
| `src-tauri/src/resolver/mod.rs` | Read-only specifier resolution against in-memory inventory paths; tsconfig alias parsing |
| `src-tauri/src/graph/mod.rs` (rewritten) | Deterministic node/edge assembly, finding collections, and `AnalysisSummary` |
| `src-tauri/src/commands/analysis.rs` | `analyze_repository(path, options)` Tauri command |

Data flow: user selects a repository → `scan_repository` returns the inventory → the store auto-runs `analyze_repository` → the command re-runs the scanner internally → the engine canonicalizes the root, loads root `tsconfig.json`, and reads bounded source files → the analyzer extracts facts → the resolver classifies each specifier → `GraphBuilder` deduplicates/sorts → `DependencyGraph` returns to the UI's Analysis tab. Re-running the scanner inside the command keeps the analyzed inventory and returned paths in agreement.

## Supported syntax

Supported languages: **TypeScript, TSX, JavaScript, JSX**. **Python, Rust, Go, and other languages are explicitly not implemented**; unsupported files are skipped, not treated as errors.

Extraction is syntax-driven (tree-sitter node kinds and named fields), not regex-based over raw text. The grammar's anonymous `type` token is inspected only to classify type-only imports.

| Category | Extracted facts |
| --- | --- |
| ES imports | default, named (with aliases), namespace, side-effect, type-only (statement-level and inline specifier-level) |
| Re-exports | named re-exports and `export *` from a source |
| Dynamic references | `import('...')` and `require('...')` when the argument is a static string |
| Exports | named, default, and re-export |
| Symbols | functions, classes, interfaces, type aliases, enums, and simple identifier variables, each with `path`, `name`, `kind`, `line`, `column`, and `exported` |

Non-literal dynamic references (for example `import(moduleName)` or `require(pathFromVariable)`) are recorded as **unsupported**, never executed and never resolved. Re-export chains are represented as edges, not inlined.

## Resolution rules

The resolver uses only normalized repository-relative paths from the in-memory inventory — no filesystem access in the resolver. Direction is always importer → dependency.

1. **Relative specifiers** (`.`/`..`) are normalized against the importer's directory; `.` and `..` are resolved lexically. A path that escapes the repository root is rejected as unresolved.
2. **Extension candidates** are tried in order: exact existing path first, then `.ts`, `.tsx`, `.js`, `.jsx`, `.mjs`, `.cjs`, `.d.ts`, then `index.<ext>` files.
3. **TypeScript path aliases** come from root-level `tsconfig.json`: strict JSON first, then a conservative JSONC pass that strips comments and trailing commas. `baseUrl` and `paths` (including `*` wildcards) are supported; the longest matching pattern wins.
4. **Absolute/root-relative specifiers** resolve only when a real file exists in the inventory.
5. **Bare specifiers** are internal if a repository-root-relative file exists; otherwise they are external packages. External package name is the first segment, or the first two segments for `@scope/name`. External packages are **never** reported as missing local files.
6. **`#`-prefixed package imports** are classified as unsupported (the imports map is not configured).

Examples:

| Importer | Specifier | Extra condition | Result |
| --- | --- | --- | --- |
| `src/app.ts` | `./lib/util` | `src/lib/util.ts` in inventory | internal → `src/lib/util.ts` |
| `src/app.ts` | `./lib` | `src/lib/index.ts` in inventory | internal → `src/lib/index.ts` |
| `src/app.ts` | `../root` | `root.ts` in inventory | internal → `root.ts` |
| `src/app.ts` | `../../secret` | would escape root | unresolved |
| `src/app.ts` | `@app/lib/util` | `paths: { "@app/*": ["src/*"] }` | internal → `src/lib/util.ts` |
| `src/app.ts` | `react` | no matching in-repo file | external → `external:react` |
| `src/app.ts` | `@scope/pkg/subpath` | no matching in-repo file | external → `external:@scope/pkg` |
| `src/app.ts` | `#internal` | imports map not configured | unsupported |

## Graph contract summary

Rust types are mirrored in `src/types/contracts.ts`; JSON crosses the Tauri IPC boundary.

| Type | Meaning |
| --- | --- |
| `DependencyNode` | `id`, `label`, `kind`, `language`, `path`; internal id = normalized repo-relative path, external id = `external:<package>` |
| `DependencyEdge` | `from`, `to`, `specifier`, `kind`, `typeOnly`, `line`, `column`; always importer → dependency |
| `UnresolvedImport` | `source`, `specifier`, `line`, `reason` — relative/alias target absent or escaping root |
| `UnsupportedImport` | `source`, `specifier`, `line`, `reason` — non-literal reference or `#`-import |
| `ParseFailure` | `path`, `message` — syntax/read failure with a user-readable reason |
| `ExternalDependency` | `package`, `importers` — count of distinct importers |
| `SymbolRecord` | `path`, `name`, `kind`, `line`, `column`, `exported` |
| `AnalysisSummary` | `filesAnalyzed`, `filesSkipped`, `nodes`, `internalEdges`, `externalDependencies`, `unresolvedImports`, `unsupportedReferences`, `parseFailures`, `symbols`, `analysisDurationMs`, `truncated` |
| `DependencyGraph` | `root`, `nodes`, `edges`, `unresolved`, `unsupported`, `external`, `parseFailures`, `symbols`, `summary` |
| `AnalysisOptions` | `maxSourceBytes`, `maxFiles`, `maxEdges`, `includeTypeOnly` |

Nodes, edges, unresolved/unsupported entries, parse failures, and symbols are deduplicated via ordered sets/maps and sorted. JSON is deterministic; `analysisDurationMs` varies by design.

## Limits and defaults

| Bound | Default | Hard cap (Rust clamp) |
| --- | --- | --- |
| `maxSourceBytes` per source file | 1,000,000 bytes | 10,000,000 bytes |
| `maxFiles` | 5,000 | 50,000 |
| `maxEdges` | 100,000 | 500,000 |
| `includeTypeOnly` | `true` | — |
| `MAX_FACTS_PER_FILE` extraction nodes | 2,000 (fixed, not user-configurable) | — |

The scanner's M001 defaults (2 MB per file, 50,000 files) are separate and unchanged. `analyze_repository` re-runs the scanner with its default scan options. Limits are sanitized/clamped in Rust regardless of UI input. When a limit is reached, `summary.truncated` is set and the UI shows a partial-results notice. There is no parser timeout because tree-sitter 0.27.2 has no such API; see [PARSER_COMPATIBILITY.md](PARSER_COMPATIBILITY.md) and ADR-011.

## Security boundaries

- No repository code, script, hook, or config is executed; no build/package action is derived from repository contents.
- No network calls; no source code uploaded or logged. Findings expose paths, specifiers, symbols, and line/column locations, never source contents.
- Scanner exclusions are reused (`.git`, `node_modules`, virtual environments, build directories; `.env`/secret-like files excluded).
- Analysis reads re-check canonical containment, reject paths containing `..` that escape the root, and reject symlinks.
- Invalid UTF-8 and oversize files are reported as parse failures and skipped; a per-file byte cap applies to every read.
- External packages are classified from specifiers only, never by touching the filesystem or the network.
- AI remains disabled; no secrets are read or displayed.

## Failure policy

- Malformed files: `root_node().has_error()` sets `parseFailed` plus a user-readable message (first `ERROR`/`MISSING` node and line). Partial facts are kept and analysis continues with other files.
- Invalid UTF-8, oversize files, unreadable files, symlinks, and traversal attempts become parse failures with reasons; the pipeline continues.
- Non-literal dynamic references are recorded in `unsupported`, not guessed or executed.
- Missing relative/alias targets become `unresolved` with a reason; missing bare packages become external dependencies, not missing local files.
- Work caps set `truncated` rather than failing the whole analysis.

## Test coverage

The current pre-final-QA Windows baseline has **44 Rust unit tests + 2 fixture-based integration tests = 46 Rust tests**, and **19 frontend Vitest tests** (the M002 baseline was 42 Rust + 8 frontend; M003 added storage and graph-related tests). (One scanner unit test is `#[cfg(unix)]` and is only compiled on Unix.) Final QA results are recorded by the mission owner in [CHANGELOG.md](../CHANGELOG.md) and [ROADMAP.md](../ROADMAP.md).

The fixture-based integration test (`src-tauri/tests/analysis_integration.rs`, fixture `src-tauri/tests/fixtures/sample-ts/`) drives the full scan → analyze → graph path and covers: path aliases, absolute extension imports, re-exports, dynamic imports, `require`, missing imports, malformed files, `.env` exclusion, `node_modules` exclusion, deduplication, and deterministic JSON (with `analysisDurationMs` normalized).

Unit tests cover: named/default/namespace/side-effect imports, type-only and inline type imports, re-exports, TSX/JSX, relative/index/external resolution, traversal rejection, extension candidates, external package naming, malformed-source partial facts, invalid UTF-8, oversize and size-cap handling, file/edge caps, deduplication, and contract camelCase serialization across Rust and TypeScript.

## Downstream consumers: interactive graph and optional cache

The `DependencyGraph` produced by this pipeline is now consumed in two additional places in Mission 003. Neither changes the resolution rules or the contract above.

- **Interactive graph.** The Graph workspace tab projects the real graph into `@xyflow/react` nodes and edges with node/edge selection, search, language and external-package filters, a details panel, and a bounded deterministic layout. All nodes and edges come from analysis output; no dependencies are fabricated and no repository code is run to build the graph. See [GRAPH_VISUALIZATION.md](GRAPH_VISUALIZATION.md).
- **Optional cache.** Each successful analysis is serialized and cached in an app-data-dir SQLite database keyed by the repository root; an optional `load_cached_analysis` command exists, and a Clear cache action removes entries. Only graph metadata is stored — never source contents, credentials, or secrets — and caching failures do not affect analysis. See [PERSISTENCE.md](PERSISTENCE.md).

## Known limitations

- No Python, Rust, Go, or other analyzers; those files are skipped.
- No bundler/webpack alias resolution beyond tsconfig `paths`; no monorepo workspace resolution.
- No type-aware symbol resolution; analysis is syntactic only.
- Re-export chains are edges, not inlined.
- The interactive graph is bounded (250 nodes / 500 edges) and uses a deterministic layered layout with a stable fallback for cycles; no cycle-aware layout optimization or browser FPS measurement exists. See [GRAPH_VISUALIZATION.md](GRAPH_VISUALIZATION.md).
- The cache is keyed by repository root only; automatic session restore is not wired up (`load_cached_analysis` is available but unused by the store), and schema migrations are forward-only. See [PERSISTENCE.md](PERSISTENCE.md).
- No AI features; the layer remains disabled.
- The CI workflow template is still unvalidated, and a desktop-window end-to-end scan/analysis roundtrip has not yet been verified.
- `tree-sitter-typescript` 0.23.2 is old (last published 2024-11-11); see [PARSER_COMPATIBILITY.md](PARSER_COMPATIBILITY.md) for the ABI rationale and revisit trigger.

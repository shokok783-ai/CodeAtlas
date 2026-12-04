# CodeAtlas

> **Understand any codebase. See how everything connects.**

> **Status: Mission 003 — interactive graph and local cache implemented.** The Mission 001 foundation (safe scanner, real Tauri command, dark UI shell) and Mission 002 static analysis (real tree-sitter parsing, import resolution, deterministic dependency-graph data for the TypeScript/TSX/JavaScript/JSX family) are intact. M003 adds an interactive `@xyflow/react` graph with filtering and inspection, plus an optional SQLite analysis cache. AI and additional languages remain planned. See [ROADMAP.md](ROADMAP.md), [ARCHITECTURE.md](ARCHITECTURE.md), [docs/STATIC_ANALYSIS.md](docs/STATIC_ANALYSIS.md), [docs/GRAPH_VISUALIZATION.md](docs/GRAPH_VISUALIZATION.md), [docs/PERSISTENCE.md](docs/PERSISTENCE.md), and [docs/PARSER_COMPATIBILITY.md](docs/PARSER_COMPATIBILITY.md).

> **Publication status (Mission 004 Phase 1):** not published yet. The authenticated GitHub account passed the security audit, but repository creation was denied by token permissions (`403 Resource not accessible by personal access token`). No repository, remote commit, or release exists; see [CHANGELOG.md](CHANGELOG.md) for the exact blocker.

CodeAtlas is a local-first, AI-optional desktop application for codebase intelligence. Point it at a repository on your machine: it builds a structured inventory of files and languages, then extracts imports, exports, symbols, and module relationships for supported source files — without executing or uploading any repository code.

## What CodeAtlas is

- A **desktop app** that runs entirely on your machine (Tauri 2 + React).
- A **static analyzer**: it reads repository files and reasons about their structure using pinned, spike-verified tree-sitter grammars.
- A **map maker**: repository structure, language breakdown, and — since M002 — dependency-graph *data* for the JavaScript/TypeScript family; since M003 that data is also rendered as an interactive graph.
- An **optional AI assistant**: any AI use is opt-in, user-configured, and never required for the core experience. Still disabled.

## What CodeAtlas is not

- Not a generic chatbot, and not an AI code editor.
- Not a hosted service: there is no account, no cloud backend, and no automatic upload of your source code.
- Not a code runner, build tool, test runner, or linter. **Repository code is never executed.**
- Not a replacement for IDEs, version control, or static type checkers. Analysis is syntax-aware but not type-aware.
- Not finished: M001 delivered the foundation, M002 the analysis engine, and M003 interactive visualization and an optional local cache; AI and other languages remain planned.

## Features

Status is relative to Mission 003. "Planned" items are proposals, not commitments.

| Feature | Status |
| --- | --- |
| Native repository picker (directory dialog) | Implemented in M001 |
| Gitignore-aware filesystem scanning with default excludes | Implemented in M001 |
| Safe scanning defaults: symlinks skipped, size/count limits, canonicalized root | Implemented in M001 |
| Language detection by file extension | Implemented in M001 |
| File inventory and per-language statistics | Implemented in M001 |
| Real Tauri command returning structured `ScanResult` (`scan_repository`) | Implemented in M001 |
| Professional dark developer UI: navigation sidebar, repository selection, architecture workspace, analysis status, empty state | Implemented in M001 |
| Shared, mirrored Rust/TypeScript data contracts | Implemented in M001; extended in M002 |
| Tree-sitter parsing with spike-verified, exact-pinned grammars | Implemented in M002; see [docs/PARSER_COMPATIBILITY.md](docs/PARSER_COMPATIBILITY.md) |
| Syntax-aware import/export/symbol extraction for TypeScript, TSX, JavaScript, JSX | Implemented in M002 |
| Import resolution: relative paths, extensions, index files, tsconfig path aliases, external packages | Implemented in M002 |
| Deterministic dependency graph contracts (`DependencyGraph`) | Implemented in M002 |
| `analyze_repository(path, options)` Tauri command | Implemented in M002 |
| Analysis UI: auto-run after scan, Inventory/Analysis tabs, summary, dependencies, unresolved, parse failures, symbols, dynamic references | Implemented in M002 |
| Interactive graph rendering with `@xyflow/react` 13.0.3: node/edge selection, pan/zoom, search, language and external-package filters, reset, details panel | Implemented in M003; see [docs/GRAPH_VISUALIZATION.md](docs/GRAPH_VISUALIZATION.md) |
| Deterministic layered left-to-right graph layout with bounded node/edge limits and a measured projection budget | Implemented in M003 |
| Workspace tabs Inventory / Analysis / Graph; sidebar Analysis and Graph items enabled after analysis | Implemented in M003 |
| Local persistence with SQLite (`rusqlite` 0.43.0, bundled) in the app data directory, schema versioning, migrations, clear-cache | Implemented in M003; see [docs/PERSISTENCE.md](docs/PERSISTENCE.md) |
| Tauri commands `cache_analysis`, `load_cached_analysis`, `clear_analysis_cache` | Implemented in M003 |
| Rust scanner unit tests | Implemented and tested in M001 (14 Rust tests passing) |
| Full Rust suite + fixture integration + storage tests; frontend Vitest tests | 44 Rust unit tests + 2 fixture integration tests = 46 Rust tests; 19 frontend Vitest tests (pre-final-QA baseline) |
| AI-assisted explanations and docs generation | Planned, opt-in; still disabled, no network calls |
| Python, Rust, Go analyzers | Planned; explicitly not implemented |
| Cycle-aware layout optimization and documentation generation | Planned proposals only; see [ROADMAP.md](ROADMAP.md) |
| Cross-platform release builds and validated CI | Planned |

`@xyflow/react` and `rusqlite` are real dependencies, installed and used; earlier documentation calling them "planned" or "not installed" referred to M002 and has been superseded by M003. Details and rationale are in [docs/DECISIONS.md](docs/DECISIONS.md) (ADR-012, ADR-013).

## Quick start

Prerequisites: Node.js 24+, a Rust toolchain >= 1.94 (the `tauri-plugin-dialog` crate requires Rust 1.94; `tauri` itself requires >= 1.92), and platform Tauri prerequisites. On Windows 11, the WebView2 runtime and Visual Studio C++ build tools are required.

```powershell
npm install
npm run tauri dev
npm run build
npm test
npm run lint
npm run typecheck
```

Run these from the `codeatlas` directory. `npm run tauri dev` launches the desktop app; the other commands cover production frontend build, unit tests, linting, and type checking. Rust-side tests (unit, fixture-based integration, and storage tests) are run separately with `cargo test --manifest-path src-tauri/Cargo.toml`.

After a successful repository scan the app automatically runs `analyze_repository` and opens the **Analysis** tab. The **Inventory** tab keeps the M001 file/language view, the **Graph** tab renders the interactive dependency graph, and the status panel shows analysis and cache state. Analysis is bounded by default (1 MB per source file, 5,000 files, 100,000 edges; type-only imports included); see [docs/STATIC_ANALYSIS.md](docs/STATIC_ANALYSIS.md). Graph rendering is separately bounded to 250 nodes and 500 edges; see [docs/GRAPH_VISUALIZATION.md](docs/GRAPH_VISUALIZATION.md). Each successful analysis is cached locally when possible; see [docs/PERSISTENCE.md](docs/PERSISTENCE.md).

The parser compatibility spike is independent of the app build. To re-run it:

```powershell
$env:CARGO_TARGET_DIR=(Resolve-Path 'src-tauri/target').Path
cargo test --manifest-path spikes/parser-compat/Cargo.toml
```

All scripts above were verified against `package.json` and executed successfully on the development machine before this documentation update.

## Architecture

CodeAtlas is organized into eight layers: desktop application, repository scanner, language detection, static analysis, dependency graph, visualization, local data, and optional AI. The scanner and language detection are real from M001; static analysis (parsing, resolution) and deterministic graph assembly are real in M002 for the JavaScript/TypeScript family. Visualization (interactive graph) and local data (SQLite cache) are implemented in M003; AI remains interface-only. The analysis pipeline re-runs the scanner internally so inventory and returned paths agree.

See [ARCHITECTURE.md](ARCHITECTURE.md) for layer responsibilities, the M003 data flow, contracts, extension points, and security boundaries. Research and version rationale live in [docs/RESEARCH.md](docs/RESEARCH.md); design decisions in [docs/DECISIONS.md](docs/DECISIONS.md); parsing details in [docs/STATIC_ANALYSIS.md](docs/STATIC_ANALYSIS.md) and [docs/PARSER_COMPATIBILITY.md](docs/PARSER_COMPATIBILITY.md); graph and cache specifics in [docs/GRAPH_VISUALIZATION.md](docs/GRAPH_VISUALIZATION.md) and [docs/PERSISTENCE.md](docs/PERSISTENCE.md).

## Security

CodeAtlas treats every scanned repository as untrusted input.

- Repository source code is **never executed** — no build scripts, hooks, or dependency installers. Dynamic `import()` and `require()` are recorded only when their argument is a static string; non-literal references are reported as unsupported, never evaluated.
- No source code is uploaded anywhere; there is no telemetry or cloud sync, and source contents are not logged.
- Scanning is read-only, gitignore-aware, and bounded (file size and file count limits).
- `.git`, `node_modules`, virtual environments, and build directories are excluded by default; symlinks are skipped, including in analysis reads.
- Paths are canonicalized before scanning; analysis re-checks canonical containment and rejects traversal outside the selected root.
- Analysis reads are size-bounded, require valid UTF-8, and report oversize/invalid files as parse failures instead of crashing.
- The optional local cache writes only to `codeatlas.db` in the OS application data directory — never into the scanned repository — and stores only serialized graph metadata (paths, counts, edges, symbols), never source contents, credentials, or secrets. Cache failures do not block analysis.
- Graph rendering is bounded (250 nodes / 500 edges) and only projects real analysis results; no repository code is evaluated to build the graph.
- The optional AI layer is disabled by default and uses only a user-supplied endpoint and key, if enabled at all.

Full details, supported versions, and reporting instructions are in [SECURITY.md](SECURITY.md). Please report vulnerabilities privately, never in a public issue.

## License

Apache License 2.0 — see [LICENSE](LICENSE). We chose Apache-2.0 because it is permissive, widely accepted in open source, and includes an explicit patent grant, which matters for a tool that developers and organizations will adopt. Rationale is recorded in [ADR-003](docs/DECISIONS.md).

## Contributing

Contributions are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) for setup, conventions, testing expectations, and the PR process, and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) before participating.

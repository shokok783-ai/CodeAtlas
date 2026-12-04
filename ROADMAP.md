# Roadmap

This document separates what Missions 001–003 actually deliver from what later missions only propose. Everything under "Mission 004 and beyond" is a **proposal, not a commitment**: scope, ordering, and versions may change after review.

Current status: **Mission 003 — interactive graph visualization and local persistence implemented** (on the M001/M002 foundation).

## Mission 001 — Foundation (delivered)

Goal: a working local-first desktop shell that can select a repository, scan it safely, show a file/language inventory, and define the contracts the rest of the product will grow into.

### Done criteria and current status

| Criterion | Status |
| --- | --- |
| Verified development environment and pinned, documented dependencies | Implemented; details in [docs/RESEARCH.md](docs/RESEARCH.md) |
| Architecture design with eight layers and shared contracts | Implemented; details in [ARCHITECTURE.md](ARCHITECTURE.md) |
| Project scaffold for Tauri 2 + React 19 + TypeScript + Vite | Implemented |
| Rust repository scanner: gitignore-aware traversal, default excludes, symlinks skipped, size/count limits, canonicalized root | Implemented and unit-tested (14 Rust tests passing) |
| Language detection and per-language statistics | Implemented |
| `scan_repository` Tauri command with structured result and user-readable errors | Implemented |
| Native directory picker wired to the scan command | Implemented |
| Mirrored Rust/TypeScript data contracts | Implemented |
| Professional dark UI: sidebar, repository selection, architecture workspace, analysis status, empty state | Implemented; typechecked, linted and production-built; not yet exercised in a live desktop window |
| Optional AI layer interface, disabled by default, no network calls | Interface only |
| Documentation set, including security policy and contribution guide | Implemented |

### Explicitly out of scope for Mission 001

- Dependency graph extraction and symbol/import analysis.
- Architecture graph rendering beyond the UI shell.
- Local persistence and cached indexes.
- Any network call or AI explanation.
- Docs generation.
- Release packaging and cross-platform CI validation.

### Verification

- `npm run typecheck`, `npm run lint`, `npm test` (5/5), `npm run build` — passed.
- `cargo test --manifest-path src-tauri/Cargo.toml` (14/14) — passed.
- `npm run tauri build -- --no-bundle` — passed; release binary produced.
- Not verified: installer packaging, live desktop-window interaction, and cross-platform CI.

## Mission 002 — Static analysis (delivered)

Goal: add real, bounded static analysis to the M001 foundation — parse supported source files, resolve imports, assemble a deterministic dependency graph, and expose it in the existing UI — without executing or uploading repository code.

### Done criteria and current status

| Criterion | Status |
| --- | --- |
| Gate 0 parser compatibility spike: crates.io metadata checked, compile-time + runtime spike passed 3/3 for TypeScript, TSX, JavaScript | Implemented; exact versions and node shapes in [docs/PARSER_COMPATIBILITY.md](docs/PARSER_COMPATIBILITY.md) |
| Exact-pinned tree-sitter core and grammars in `src-tauri/Cargo.toml`; no dependency added to the app before the spike passed | Implemented (`=0.27.2`, `=0.23.2`, `=0.25.0`); see ADR-008 |
| Syntax-aware extraction (no regex as primary method): imports, re-exports, dynamic/CommonJS references with static strings, exports, symbols | Implemented for TypeScript, TSX, JavaScript, JSX; see [docs/STATIC_ANALYSIS.md](docs/STATIC_ANALYSIS.md) and ADR-009 |
| Malformed files: `has_error()` → parse failure + readable message; partial facts kept; analysis continues | Implemented |
| Non-literal dynamic references recorded as unsupported, never executed or resolved | Implemented |
| Resolver: relative paths with lexical `.`/`..`, extension/index candidates, tsconfig `paths` aliases, root-relative files, bare vs external packages, `#`-imports unsupported | Implemented; inventory-only, no filesystem access in the resolver |
| Deterministic graph contracts: importer→dependency edges, deduplicated/sorted nodes and findings, mirrored Rust/TypeScript types | Implemented; see ADR-010 |
| `analyze_repository(path, options) -> DependencyGraph` Tauri command, re-running the scanner internally | Implemented and registered alongside `scan_repository` |
| Bounded work: file-size cap, source byte cap, file/edge caps, per-file extraction cap, Rust-side clamping | Implemented; no parser timeout exists in tree-sitter 0.27.2, see ADR-011 |
| Frontend: auto-run analysis after a successful scan, Inventory/Analysis tabs, Analysis nav item, status info, AnalysisView sections with loading/empty/error states | Implemented; existing dark UI and M001 functionality retained; graph visualization added later in M003 |
| Tests: Rust unit tests plus fixture-based integration test over scan → analyze → graph, and frontend Vitest tests | Implemented; 40 Rust unit tests + 2 fixture-based integration tests = 42 Rust tests, 8 frontend tests on the Windows baseline (one scanner test is `#[cfg(unix)]`) |
| Documentation: parser compatibility, static analysis guide, updated architecture/README/changelog, new ADRs | Implemented |

### Explicitly out of scope for Mission 002

- Python, Rust, Go, or any other non-JS-family analyzers.
- Interactive graph visualization with `@xyflow/react` (not installed in M002; installed in M003).
- Local persistence, caching, and schema migrations (added in M003).
- AI explanations, documentation generation, and network calls.
- Bundler/webpack alias resolution beyond tsconfig `paths`, and monorepo workspace resolution.
- Type-aware symbol resolution; inlining re-export chains.
- Validated cross-platform CI and release packaging.
- Desktop-window end-to-end scan/analysis verification.

### Verification

- `npm run typecheck`, `npm run lint`, `npm test` (8/8), `npm run build` — passed.
- `cargo test --manifest-path src-tauri/Cargo.toml` — 42/42 passed (40 unit + 2 integration).
- `npm run tauri build -- --no-bundle` — passed; release binary produced.
- Parser compatibility spike: 3/3 passed with pinned grammar versions.
- Not verified: installer packaging, live desktop-window interaction, cross-platform CI.

## Mission 003 — Interactive graph and local persistence (delivered)

Goal: render the M002 `DependencyGraph` as a usable interactive graph without fabricating data or executing repository code, keep the rendering bounded and observable, and add an optional local cache that never writes into the analyzed repository.

### Done criteria and current status

| Criterion | Status |
| --- | --- |
| Graph technology selected and verified: `@xyflow/react` 13.0.3, MIT, peer deps React/react-dom/@types >=18 (project React 19.3.1), Node >=20, repository `github.com/xyflow/xyflow`, npm last modified 2026-11-23 (actively maintained) | Implemented; recorded as ADR-012. Context7 MCP was unavailable (invalid API key), so verification used npm registry metadata and official reactflow.dev docs |
| Projection of the real Rust `DependencyGraph` only, no fabricated dependencies; internal id = normalized repo-relative path, external id = `external:<package>`; stable composite edge id `from\|to\|specifier\|kind\|line\|column`; defensive dedup | Implemented in `src/lib/graphView.ts` |
| Visual distinction: internal solid border, external dashed gray border, unresolved source nodes amber border plus count badge | Implemented in `src/components/GraphView.tsx` |
| Interactions: node/edge selection, pan/zoom with React Flow + Controls, filename/module/path search, language checkboxes, external-package toggle, reset filters, details panel (node identity/language/outgoing/incoming/unresolved/symbols; edge from/to/kind/type-only/line:column), clear selection, empty/loading/error states | Implemented |
| Workspace tabs Inventory / Analysis / Graph; sidebar Architecture / Analysis / Graph items enabled after analysis; status panel shows analysis state | Implemented |
| Performance strategy: pure deterministic left-to-right layered layout (no `dagre`/`elkjs`), `useMemo` keyed on graph+filters, `nodeTypes` outside the component, `React.memo` node, `useCallback` handlers, node data held in projection rather than read from the React Flow store | Implemented; see [docs/GRAPH_VISUALIZATION.md](docs/GRAPH_VISUALIZATION.md) |
| Bounded rendering: `GRAPH_LIMITS.maxNodes = 250`, `maxEdges = 500`, truncation reported with omitted counts and a filter-narrowing suggestion; empty graphs and disconnected components handled | Implemented |
| Measured budget: a generated 400-node graph projected and laid out in 1.18 ms in Node on the Windows baseline; test asserts < 1000 ms. Browser rendering FPS was **not** measured | Implemented and measured as stated; no FPS claim |
| Local persistence: SQLite via `rusqlite` 0.43.0 (bundled); alternatives (localStorage/IndexedDB, Tauri store plugin, plain JSON files) evaluated; `AnalysisStore` trait with `SqliteStore`; DB at app data dir / `codeatlas.db`; schema v1 via `PRAGMA user_version`; table `analysis_cache(root_key PRIMARY KEY, payload TEXT, created_at TEXT, schema_version INTEGER)` plus index; forward-only idempotent migration; newer schema rejected | Implemented; recorded as ADR-013; see [docs/PERSISTENCE.md](docs/PERSISTENCE.md) |
| Only serialized `DependencyGraph` metadata stored (paths, counts, edges, symbols); no source contents, credentials, or secrets; cache is optional and failures only change a UI status label | Implemented |
| Tauri commands `cache_analysis(graph)`, `load_cached_analysis(root)`, `clear_analysis_cache`; frontend wrappers; store caches each successful analysis and exposes `clearCache`; Analysis view shows cache status and a Clear cache button | Implemented. `load_cached_analysis` is available but not wired into automatic session restore |
| Rust storage tests (schema creation, put/get/clear roundtrip, replace-without-duplicates, reject-newer-schema-version) and frontend graph tests (projection, dedup, search, language filter, external toggle, unresolved highlight, limits, selection details, deterministic layout, performance budget, persisted contract shape) | Implemented; pre-final-QA baseline: 46 Rust tests (44 unit + 2 fixture integration) and 19 frontend Vitest tests passing |
| Documentation: graph and persistence guides, ADR-012/ADR-013, updated README/ARCHITECTURE/CHANGELOG/ROADMAP/STATIC_ANALYSIS | Implemented |

### Explicitly out of scope for Mission 003

- Additional language analyzers (Python, Rust, Go); proposed for M004.
- Cycle detection and cycle-aware layout optimization.
- Documentation generation.
- AI explanations and any network calls; the layer remains disabled.
- Automatic session restore from the cache and root-change invalidation rules beyond the key.
- Bundler/webpack alias resolution beyond tsconfig `paths`, and monorepo workspace resolution.
- Type-aware symbol resolution and inlining re-export chains.
- Validated cross-platform CI and release packaging.
- Desktop-window end-to-end scan/analysis verification and browser FPS measurement.

### Verification

- `npm run typecheck`, `npm run lint`, `npm test` (19/19), `npm run build` — passed.
- `cargo test --manifest-path src-tauri/Cargo.toml` — 46/46 passed (44 unit + 2 integration).
- `npm run tauri build -- --no-bundle` — passed; release binary produced.
- 400-node projection measured at 1.18 ms in Node (budget < 1000 ms); browser FPS not measured.
- Not verified: installer packaging, live desktop-window interaction, cross-platform CI.

- Pre-final-QA baseline recorded on the Windows development machine: 46 Rust tests passing (44 unit + 2 fixture-based integration) and 19 frontend Vitest tests passing; a generated 400-node graph projected and laid out in 1.18 ms in Node (test threshold < 1000 ms).
- Not measured: browser rendering FPS. Not verified in this environment: installer packaging, live desktop-window interaction, and cross-platform CI.

## Mission 004 Phase 1 — Release preparation (in progress)

- **Repository audit:** no local Git repository or remotes existed; Git was initialized locally after inspection.
- **Security audit:** publishable text files were scanned for secrets, credentials, private emails, local absolute paths and key material; findings were sanitized before staging.
- **Local commit:** reviewed source files were staged and committed locally; the commit hash is recorded in [CHANGELOG.md](CHANGELOG.md).
- **Publication blocker:** GitHub authentication succeeded, but repository creation returned `403 Resource not accessible by personal access token`. No public repository or remote push is claimed. Required settings are documented in [CHANGELOG.md](CHANGELOG.md) and the Mission 004 report.

## Mission 004 and beyond — proposals only

None of the items below are started or promised. Each is a candidate deliverable to be scoped and approved in its own mission. M003 produced a working interactive graph and an optional cache; the proposals below extend that foundation.

### Proposal: Additional language analyzers

- Deliverable: add Python, Rust, and Go via the `StaticAnalyzer` trait and pinned grammars, following the Gate 0 spike pattern in [docs/PARSER_COMPATIBILITY.md](docs/PARSER_COMPATIBILITY.md).
- Deliverables for review: per-language grammar compatibility matrix, node-shape notes, extraction tests, and failure policy parity with the JS family.
- Status: **proposal only**. These languages are still not implemented; unsupported files are skipped, not reported as errors.

### Proposal: Cycle detection and improved layout

- Deliverable: detect dependency cycles and add cycle-aware layout/clustering, with reviewable visual conventions and tests.
- Deliverables for review: cycle representation contract changes (if any), layout strategy for strongly connected components, and accessibility review.
- Constraint: preserve the deterministic node/edge identity rules and the rendering budget from M003.
- Status: **proposal only**. M003 assigns a stable fallback column to nodes in cycles or unreachable from a root; no cycle optimization is implemented.

### Proposal: Documentation generation

- Deliverable: generate developer-facing documentation drafts from the analysis graph, with no network calls in the default configuration.
- Deliverables for review: output format, scope, and a clear statement that generated docs are derived from syntax facts, not type-aware semantics.
- Status: **proposal only**; nothing was added in M003.

### Proposal: Optional AI integration with explicit consent

- Deliverable: explanations and documentation drafts generated only when the user explicitly opts in, with a user-supplied endpoint and key.
- Deliverables for review: consent UX, exact payload contents, redaction policy for secrets, cost/failure handling, and a clear "AI is off" default state.
- Constraint: no network calls in the default configuration; no source code leaves the machine without an explicit user action.
- Status: **proposal only**; the AI layer remains a disabled interface.

### Proposal: Quality and packaging

- Deliverable: validate the proposed CI workflow in [.github/workflows/ci.yml](.github/workflows/ci.yml) on both Linux and Windows, then add release packaging.
- Note: the workflow file is currently a template/proposal and has not been validated in this environment.
- Status: **proposal only**; no CI or packaging changes were made in M003.

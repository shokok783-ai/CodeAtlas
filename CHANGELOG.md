# Changelog

All notable changes to CodeAtlas will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and this project has not yet reached its first tagged release. No version numbers are invented here; entries accumulate under `[Unreleased]` until a release is actually cut.

## [Unreleased]

### Added

- Environment discovery and documented, verified toolchain versions for Windows 11 development.
- Library research with source URLs and compatibility caveats in [docs/RESEARCH.md](docs/RESEARCH.md).
- Architecture design covering eight layers, shared contracts, data flow, extension points, and security boundaries in [ARCHITECTURE.md](ARCHITECTURE.md).
- Architectural decision records for desktop stack, TypeScript pin, license, Rust scanning core, AI-optional design, and local-first persistence in [docs/DECISIONS.md](docs/DECISIONS.md).
- Initial project documentation set: README, contributing guide, code of conduct, security policy, roadmap, and GitHub issue/PR templates.
- Project scaffold for a Tauri 2 desktop application with a React 19 + TypeScript + Vite frontend.
- A repository scanner implemented in Rust with unit tests: gitignore-aware traversal, default excludes, symlinks skipped, file size and count limits, and canonicalized root handling.
- Language detection by file extension and per-language file/byte statistics.
- A real `scan_repository(path, options)` Tauri command returning a structured `ScanResult` or a user-readable error.
- Native directory picker integration via `@tauri-apps/plugin-dialog`.
- Shared data contracts mirrored in `src-tauri/src/models.rs` and `src/types/contracts.ts`.
- Initial professional dark developer UI: navigation sidebar, repository selection area, main architecture workspace, analysis status area, and empty state.
- Gate 0 parser compatibility spike in `spikes/parser-compat/`: compile-time and runtime verification of tree-sitter 0.27.2 with tree-sitter-typescript 0.23.2 and tree-sitter-javascript 0.25.0 (3/3 spike tests passed), plus a `show_tree` helper used to derive node shapes. Recorded in [docs/PARSER_COMPATIBILITY.md](docs/PARSER_COMPATIBILITY.md).
- Exact-pinned (`=`) tree-sitter core and grammar dependencies in `src-tauri/Cargo.toml`; no core upgrade/downgrade on an existing tree and no app dependency added before the spike passed (ADR-008).
- Static analysis engine (`analysis/mod.rs`, `analysis/parser.rs`, `analysis/engine.rs`): syntax-aware tree-sitter extraction of imports, re-exports, static `import()`/`require()` arguments, exports, and symbols for TypeScript, TSX, JavaScript, and JSX; malformed files report parse failures and keep partial facts (ADR-009).
- Dependency resolver (`resolver/mod.rs`): relative/extension/index resolution, tsconfig `baseUrl`/`paths` aliases (strict JSON then conservative JSONC), root-relative files, bare vs external package classification, and `#`-import classification as unsupported, using only the in-memory inventory.
- Deterministic dependency graph engine (`graph/mod.rs`): deduplicated and sorted importer→dependency edges, nodes, unresolved/unsupported findings, parse failures, symbols, and `AnalysisSummary`; contracts mirrored in `src/types/contracts.ts` (ADR-010).
- Analysis bounds instead of a parser timeout: source byte cap, file/edge caps, per-file extraction cap (`MAX_FACTS_PER_FILE = 2,000`), and Rust-side clamping of caller-supplied limits (ADR-011).
- `analyze_repository(path, options) -> DependencyGraph` Tauri command, registered alongside `scan_repository`; it re-runs the scanner internally so inventory and returned paths agree.
- Frontend analysis integration: auto-run after a successful scan, Inventory/Analysis workspace tabs, Analysis sidebar item, status panel info, and `AnalysisView` with summary metrics, external packages, and Dependencies / Unresolved / Parse failures / Symbols / Dynamic sections including loading, empty, and error states.
- Fixture-based integration test (`src-tauri/tests/analysis_integration.rs` with `src-tauri/tests/fixtures/sample-ts/`) covering path aliases, absolute extension imports, re-exports, dynamic imports, `require`, missing imports, malformed files, `.env`/`node_modules` exclusion, deduplication, and determinism.
- Documentation: [docs/PARSER_COMPATIBILITY.md](docs/PARSER_COMPATIBILITY.md) and [docs/STATIC_ANALYSIS.md](docs/STATIC_ANALYSIS.md); updates to README, ARCHITECTURE, ROADMAP, and ADRs 008–011.
- **Mission 003:** Interactive graph rendering with `@xyflow/react` 13.0.3 (`src/components/GraphView.tsx`, `src/lib/graphView.ts`): a React Flow canvas with `Controls` and `Background`, node and edge selection, pan/zoom, and a details panel for nodes (identity, language, outgoing/incoming counts, unresolved list, symbols) and edges (from/to, kind, type-only, line:column), plus a clear-selection action (ADR-012).
- **Mission 003:** Graph filters — filename/module/path search, language checkboxes, external-package toggle, reset filters — with empty/loading/error states and truncation notices.
- **Mission 003:** Visual distinction of internal nodes (solid border), external packages (dashed gray border), and nodes with unresolved imports (amber border plus count badge).
- **Mission 003:** Deterministic layered left-to-right layout as a pure function with no `dagre`/`elkjs` dependency, memoized projection, `nodeTypes` defined outside the component, `React.memo` node component, `useCallback` handlers, and node data stored in the projection rather than read from the React Flow store.
- **Mission 003:** Bounded graph rendering (`GRAPH_LIMITS.maxNodes = 250`, `maxEdges = 500`) with omitted counts and a suggestion to narrow filters; a generated 400-node graph projected and laid out in 1.18 ms in Node on the Windows baseline, with a test asserting < 1000 ms. Browser FPS was not measured.
- **Mission 003:** Workspace tabs Inventory / Analysis / Graph, sidebar Analysis and Graph items enabled after analysis, and analysis state in the status panel.
- **Mission 003:** Local persistence with `rusqlite` 0.43.0 (bundled): `AnalysisStore` trait and `SqliteStore` (`src-tauri/src/storage/mod.rs`), database at `codeatlas.db` in the OS application data directory, schema version 1 via `PRAGMA user_version`, `analysis_cache` table (`root_key` primary key, `payload`, `created_at`, `schema_version`) plus an index, a forward-only idempotent migration, and rejection of a newer schema version (ADR-013).
- **Mission 003:** Tauri commands `cache_analysis(graph)`, `load_cached_analysis(root)`, and `clear_analysis_cache()` (`src-tauri/src/commands/storage.rs`), with frontend wrappers in `src/lib/tauri.ts`; the store caches each successful analysis, exposes `clearCache`, and the Analysis view shows cache status and a Clear cache button. `load_cached_analysis` is available but is not wired into automatic session restore.
- **Mission 003:** Only serialized `DependencyGraph` metadata is cached (paths, counts, edges, symbols); no source contents, credentials, or secrets. Caching is optional: a failure only changes a UI status label and never blocks analysis.
- **Mission 003:** Rust storage tests (schema creation, put/get/clear roundtrip, replace-without-duplicates, reject-newer-schema-version) and frontend graph tests (projection, dedup, search, language filter, external toggle, unresolved highlight, limits, selection details, deterministic layout, performance budget, persisted contract shape).
- **Mission 003:** Documentation — [docs/GRAPH_VISUALIZATION.md](docs/GRAPH_VISUALIZATION.md), [docs/PERSISTENCE.md](docs/PERSISTENCE.md), ADR-012 and ADR-013, plus updates to README, ARCHITECTURE, ROADMAP, and [docs/STATIC_ANALYSIS.md](docs/STATIC_ANALYSIS.md).

### Changed

- README status is now "Mission 003 — interactive graph and local cache implemented"; the feature table distinguishes M001/M002/M003 implementation from planned work (AI, additional languages, cycle detection, docs generation).
- ARCHITECTURE and ROADMAP now mark visualization and local persistence as implemented in M003; Mission 004 items are marked proposals only.
- ADR-002 notes that `@xyflow/react` is now installed at 13.0.3 (previously documented but not installed after M002).
- ADR-007 is now recorded as implemented in Mission 003; its SQLite plan is realized by ADR-013.
- The `DependencyGraph` contract is unchanged: M003 renders and caches the same data rather than introducing a new contract.

### Fixed

- Nothing yet.

### Security

- Scanning is read-only and never executes repository code; no repository source is uploaded automatically.
- Default exclusions, symlink skipping, size/count limits, and path canonicalization are applied by the scanner.
- Analysis reads re-check canonical containment, reject symlinks, cap per-file bytes, require valid UTF-8, and report oversize/invalid/syntax-error files as parse failures rather than crashing.
- Dynamic `import()` and `require()` are recognized only with static string arguments; non-literal references are recorded as unsupported and never executed. `#`-prefixed imports are classified as unsupported.
- No source contents are logged or displayed; analysis findings expose paths, specifiers, symbols, and locations only. External packages are never reported as missing local files.
- The graph is projected only from real analysis results — no fabricated dependencies and no repository code execution; rendering is bounded to 250 nodes / 500 edges.
- The optional cache writes only to `codeatlas.db` in the OS application data directory, never into the scanned repository; it stores only serialized graph metadata, never source contents, credentials, or secrets, and cache failures never block analysis.

### Verification

Executed on Windows 11 Home with Node 24.21.0, npm 11.19.0 and Rust 1.100.0:

- `npm run typecheck` — passed.
- `npm run lint` — passed.
- `npm test` — 8/8 frontend unit tests passed.
- `npm run build` — production frontend bundle built successfully.
- `cargo test --manifest-path src-tauri/Cargo.toml` — 42/42 Rust tests passed (40 unit + 2 fixture-based integration), no warnings, exit code 0.
- `npm run tauri build -- --no-bundle` — release binary built successfully.
- Gate 0 spike: `cargo test --manifest-path spikes/parser-compat/Cargo.toml` — 3/3 parser compatibility tests passed.
- Not verified: installer packaging, a live desktop-window scan/analysis roundtrip, and cross-platform CI.

Earlier Mission 001 baseline (already executed before M002):

- Executed on Windows 11 Home with Node 24.21.0, npm 11.19.0 and Rust 1.100.0:
  - `npm install` — 144 packages installed, lockfile generated.
  - `npm run typecheck` — passed.
  - `npm run lint` — passed.
  - `npm test` — 5/5 frontend unit tests passed.
  - `npm run build` — production frontend bundle built successfully.
  - `cargo test --manifest-path src-tauri/Cargo.toml` — 14/14 Rust unit tests passed, no warnings.
  - `npm run tauri build -- --no-bundle` — release application binary built successfully.
- Not verified in the Mission 001 environment: installer packaging, running the desktop window end-to-end, cross-platform CI, and the browser-to-Rust scan roundtrip in a live window.

Mission 003 pre-final-QA note (final QA still running): 46 Rust tests passing (44 unit + 2 fixture-based integration, including four new storage tests) and 19 frontend Vitest tests passing on the Windows development machine; a generated 400-node graph projected and laid out in 1.18 ms in Node (test threshold < 1000 ms). Browser rendering FPS was not measured.

Executed on Windows 11 Home with Node 24.21.0, npm 11.19.0 and Rust 1.100.0:

- `npm run typecheck`, `npm run lint`, `npm test` (19/19), `npm run build` — passed. The build emits a harmless Rolldown directive warning from `react-compiler-runtime`.
- `cargo test --manifest-path src-tauri/Cargo.toml` — 46/46 passed (44 unit + 2 fixture integration), no warnings.
- `npm run tauri build -- --no-bundle` — passed; release binary produced.
- Parser spike (M002) — 3/3 passed with pinned grammar versions.
- Performance: representative 400-node projection measured at 1.18 ms in Node; budget < 1000 ms. Browser FPS not measured.
- Not verified: installer packaging, cross-platform CI, live desktop-window scan/analysis roundtrip.
- GitHub publication status: the authenticated account was verified, but repository creation returned `403 Resource not accessible by personal access token`; no repository was created and no push was performed. Manual action is required.
- Local initial commit prepared on `main`: `18070a37ed676e2bf8ef6cdead56adab64671f29` (86 reviewed text files, no binaries). The working tree was clean before this documentation follow-up.

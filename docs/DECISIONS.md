# Architectural Decision Records

Short records of the decisions that shape CodeAtlas. Each follows Context / Decision / Consequences / Status. Related research is in [RESEARCH.md](RESEARCH.md).

## ADR-001: Tauri 2 over Electron

- **Context:** CodeAtlas must be a cross-platform desktop app that reads local repositories while remaining small, local-first, and secure. Electron would bundle a browser with every install (~100+ MB) and carries a larger memory footprint. A pure web app cannot scan the local filesystem without a local server or agent. Tauri 3.0.0-alpha.6 is not production-ready.
- **Decision:** Use Tauri 2.13.0 stable, with Rust on the backend and the system WebView for UI.
- **Consequences:** Small binary and a Rust-side security boundary for file access; Windows requires the WebView2 runtime; some platform behavior depends on the installed WebView. Cross-platform packaging still needs validation. Tauri 3 will be re-evaluated only after a stable release.
- **Status:** Accepted and implemented in Mission 001.

## ADR-002: React 19 + TypeScript + Vite for the frontend

- **Context:** The UI needs interactive workspace and graph visualization, with maintainable state and type-safe contracts across the IPC boundary. React Flow 13 targets React 19.
- **Decision:** React 19.3.1, TypeScript 5.9.3, Vite 8.4.1, `@vitejs/plugin-react` 6.3.1, Zustand 5.1.0, `@xyflow/react` 13.0.3, Vitest 5.1.2, ESLint 10.16.0 with typescript-eslint 8.74.0.
- **Consequences:** Strong typing and a fast dev loop; a dependency on the React 19 / Vite 8 ecosystem; version alignment must be maintained (see ADR-006). **Mission 002 note (superseded):** `@xyflow/react` was documented and version-researched but not installed; M002 produced graph data and tabular findings, not a rendered graph. **Mission 003 note:** `@xyflow/react` is now installed at 13.0.3 and powers the interactive graph (see ADR-012).
- **Status:** Accepted and implemented in Mission 001; graph renderer adopted in Mission 003.

## ADR-003: Apache-2.0 license

- **Context:** CodeAtlas is intended for broad open-source adoption by individual developers and organizations. The license must be permissive, well understood, and acceptable to corporate legal review.
- **Decision:** License the project under Apache License 2.0; full text in [LICENSE](../LICENSE).
- **Consequences:** Users may use, modify, and redistribute the code, including in proprietary products, subject to attribution and notice requirements. The explicit patent grant reduces adoption friction. Contributors must agree to license their contributions under the same terms.
- **Status:** Accepted and implemented in Mission 001.

## ADR-004: Rust core for scanning

- **Context:** Repository analysis touches untrusted paths, ignore rules, symlinks, and hostile file sizes. Putting this logic in the UI process would weaken isolation and make resource limits harder to enforce.
- **Decision:** Implement repository scanning and language detection in Rust, using the `ignore` crate, with canonicalized roots, default excludes, symlink skipping, and file size/count limits. Expose results to the frontend through a single command returning a structured result or a user-readable error.
- **Consequences:** A clear security boundary and unit-testable engine; a second language to maintain; contract changes must stay mirrored between Rust and TypeScript.
- **Status:** Accepted; scanner implemented in Mission 001.

## ADR-005: AI-optional architecture

- **Context:** AI-assisted explanations are part of the vision, but the product must work fully offline and must not surprise users by transmitting source code.
- **Decision:** Keep AI behind a dedicated interface at the edge of the architecture, disabled by default, with no network calls in Mission 001. When implemented, it will use only a user-supplied endpoint and key and require explicit opt-in per use.
- **Consequences:** No account or cloud service is needed; AI providers can be added later without touching core engines; consent UX and redaction policy must be designed before the layer is enabled.
- **Status:** Accepted; interface defined in Mission 001, implementation planned.

## ADR-006: Pin TypeScript 5.9.3

- **Context:** TypeScript 7.0.2 exists but `typescript-eslint` 8.74.0 declares a peer range of `>=4.8.4 <6.1.0`. Using TS 7 would break the lint toolchain.
- **Decision:** Pin TypeScript 5.9.3 for Mission 001 and treat any upgrade as a coordinated toolchain change.
- **Consequences:** Linting and type checking stay consistent; upgrading TypeScript later requires upgrading typescript-eslint and revalidating ESLint first.
- **Status:** Accepted and applied in Mission 001.

## ADR-007: Local-first persistence plan

- **Context:** Repeated scans of large repositories should not force users to re-walk the filesystem every session. Persisted data must not leak source code or be written into the analyzed repository.
- **Decision:** Plan an SQLite store using `rusqlite` 0.43.0, located in the OS application data directory, behind a local-data abstraction. Include schema versioning, migration support, and a user-visible "clear cached data" action.
- **Consequences:** Faster repeat analysis and offline operation; additional state to secure and migrate; the cache must be invalidated when a repository changes. Not installed in Mission 001 or 002.
- **Status:** Accepted and implemented in Mission 003 via the `rusqlite` 0.43.0 (bundled) store described in [ADR-013](#adr-013-sqlite-cache-with-schema-versioning).

## ADR-008: Tree-sitter core and exact grammar pins after a spike

- **Context:** The M001 `Cargo.toml` had no parser dependency. crates.io metadata showed that `tree-sitter` 0.27.2 requires `tree-sitter-language` ^0.1.9, `tree-sitter-typescript` 0.23.2 requires `tree-sitter-language` ^0.1 and `cc` ^1.1, and `tree-sitter-javascript` 0.25.0 requires `tree-sitter-language` ^0.1 and `cc` ^1.2 — semver-compatible, but ABI compatibility across a core/grammar pair still had to be proven. There was no existing parsed tree to upgrade or downgrade.
- **Decision:** Verify compatibility in an isolated compile-time + runtime spike at `spikes/parser-compat/` with exact pins (`=0.27.2`, `=0.23.2`, `=0.25.0`). Only after the spike passed (3/3 tests: TypeScript, TSX, JavaScript parsed with no grammar errors) were the same exact `=` pins adopted in `src-tauri/Cargo.toml`. No tree-sitter core upgrade/downgrade was performed on an existing tree; no parser dependency was added to the app before the spike passed.
- **Consequences:** A transitive upgrade cannot silently break the grammar/core ABI. Node shapes are tied to these exact grammar versions and are documented in [PARSER_COMPATIBILITY.md](PARSER_COMPATIBILITY.md). `tree-sitter-typescript` 0.23.2 was last published 2024-11-11 (stale but ABI-compatible); revisit if a newer grammar is needed, and re-run the spike before changing any version.
- **Status:** Accepted and implemented in Mission 002.

## ADR-009: Syntax-aware extraction over regular expressions

- **Context:** Regex over raw text cannot reliably distinguish comments, string literals, type-only syntax, or nested constructs. The graph needs precise import/export/symbol facts, and malformed files must degrade gracefully rather than crash.
- **Decision:** Extract facts from tree-sitter node kinds and named fields only: `import_statement` → `import_clause` → `named_imports` / `namespace_import` / `identifier`, `export_statement` with a `source` field as a re-export, and call expressions whose function is `import` or the identifier `require`. The grammar's anonymous `type` token is inspected *only* to classify type-only imports. A `show_tree` helper binary was used to derive these node shapes. Dynamic `import()`/`require()` are recorded only for static string arguments; other expressions become unsupported references.
- **Consequences:** Extraction is robust for the JS/TS family but coupled to the pinned grammar's node shapes; adding a language requires a grammar plus an analyzer implementation. Syntax errors set `parseFailed` with a readable message while partial facts are kept, and analysis continues with other files.
- **Status:** Accepted and implemented in Mission 002.

## ADR-010: Deterministic graph contracts with importer→dependency direction

- **Context:** Graph data crosses the Tauri IPC boundary and must be testable, diffable, and safe to re-run. Duplicate edges, traversal-order noise, and ambiguous direction would make results unreliable and future rendering misleading.
- **Decision:** Use normalized repository-relative paths as internal node ids and `external:<package>` for external nodes. Always point edges from importer to dependency. Deduplicate and sort nodes, edges, unresolved/unsupported entries, parse failures, and symbols with ordered `BTreeMap`/`BTreeSet` structures so JSON is deterministic except for `analysisDurationMs`. Mirror all types in Rust and `src/types/contracts.ts`.
- **Consequences:** Identical inputs produce byte-identical JSON, which the integration test verifies. `petgraph` is not used yet; a later interactive backend must preserve the direction and id rules. Re-export chains are edges, not inlined; resolution is syntactic, not type-aware.
- **Status:** Accepted and implemented in Mission 002.

## ADR-011: Analysis bounds instead of a parser timeout

- **Context:** `tree-sitter` 0.27.2 has no parser timeout API (verified in the crate source), so a pathological file could otherwise consume unbounded work. Repository files are untrusted input and caller-supplied options cannot be trusted either.
- **Decision:** Bound the pipeline instead: reuse the scanner's file-size cap, set `maxSourceBytes` default 1,000,000 (hard cap 10,000,000), `maxFiles` default 5,000 (hard cap 50,000), `maxEdges` default 100,000 (hard cap 500,000), and `MAX_FACTS_PER_FILE = 2,000` extraction nodes. Values are sanitized/clamped in Rust. Oversize and invalid-UTF-8 files are reported as parse failures and skipped; `truncated` is surfaced in the summary and UI.
- **Consequences:** Work is bounded without a cancellation API. Very small files with pathological node counts are still limited by the per-file extraction cap. There is no per-parse cancellation; limits may cause partial results, which are explicitly flagged rather than hidden.
- **Status:** Accepted and implemented in Mission 002.

## ADR-012: `@xyflow/react` for interactive graph rendering

- **Context:** Mission 002 produced a deterministic `DependencyGraph` but only tabular findings in the UI. Mission 003 needed an interactive canvas with node/edge selection, pan/zoom, filtering, and an inspectable details panel, while staying React-native, TypeScript-friendly, and maintainable. Alternatives considered were **Cytoscape.js** and **D3/Sigma**; both are capable but sit outside the React component model and would add adapter code. Context7 MCP was unavailable in this environment (invalid API key), so verification used **npm registry metadata** and the official **reactflow.dev** documentation instead of Context7 docs. Verified facts: `@xyflow/react` 13.0.3, MIT license, peer dependencies React / react-dom / `@types` >= 18 (the project uses React 19.3.1), engines Node >= 20, repository `github.com/xyflow/xyflow`, npm last modified 2026-11-23 (actively maintained).
- **Decision:** Adopt `@xyflow/react` 13.0.3 (already planned in ADR-002) for the visualization layer. Follow the official guidance: React Flow 13 is compiled with React Compiler, so custom node/edge components are declared outside the parent component or memoized; callbacks are memoized with `useCallback`; and components avoid reading the `nodes`/`edges` arrays from the store to prevent unnecessary re-renders. Use `ReactFlow` with `Controls`, `Background`, handles, and focusable nodes/edges for accessibility. Keep projection and layout in a pure function, without `dagre`/`elkjs`.
- **Consequences:** The graph is rendered from real analysis data with no fabricated dependencies; memo discipline is required to keep large graphs responsive. Rendering is bounded to 250 nodes / 500 edges, and projection + layout time is measured rather than browser FPS. MIT licensing and active maintenance reduce adoption risk; the React 19 / Node >= 20 alignment must be preserved.
- **Status:** Accepted and implemented in Mission 003.

## ADR-013: SQLite cache with schema versioning

- **Context:** Repeated analyses of large repositories should not always re-walk and re-parse the filesystem, but the product must remain local-first and must never write into the scanned repository. Evaluated options: **localStorage / IndexedDB** (web-side, weak integration with the Rust-produced contract, size limits), the **Tauri store plugin** (simple JSON, no schema or migrations), and **plain JSON files** (no transactions or versioning). SQLite gives a local, transactional, versioned store that fits the existing Rust contract.
- **Decision:** Use `rusqlite` 0.43.0 with the bundled feature. Define an `AnalysisStore` trait (`put`, `get`, `clear`, `version`) with a `SqliteStore` implementation; store the database as `codeatlas.db` in the OS application data directory. Schema version 1 is tracked with `PRAGMA user_version`; table `analysis_cache(root_key TEXT PRIMARY KEY, payload TEXT, created_at TEXT, schema_version INTEGER)` plus an index on `created_at`. Migration is forward-only and idempotent; a schema version newer than supported is rejected rather than silently downgraded. Only the serialized `DependencyGraph` metadata is cached. Tauri commands `cache_analysis`, `load_cached_analysis`, and `clear_analysis_cache` expose the store; caching is optional and failures do not block analysis.
- **Consequences:** Local-first repeat analysis is possible with no network calls and no repository writes. New state requires migration discipline and a clear-cache action; cache invalidation is currently keyed by repository root only. No source contents, credentials, or secrets are stored. `load_cached_analysis` is available but not yet wired into automatic session restore.
- **Status:** Accepted and implemented in Mission 003.

# CodeAtlas Architecture

CodeAtlas is a local-first desktop application built on Tauri 2. The React frontend owns presentation and interaction; the Rust backend owns filesystem access, analysis, graph assembly, and local persistence. The two sides communicate through a small, explicit command surface defined by shared data contracts.

This document describes the target architecture and labels what actually exists after Mission 003. Mission 001 delivered the scanner, language detection, command, and UI shell; Mission 002 added real static analysis and dependency-graph assembly for the JavaScript/TypeScript family; Mission 003 added interactive graph rendering and an optional SQLite cache. For version rationale see [docs/RESEARCH.md](docs/RESEARCH.md); for the reasoning behind major choices see [docs/DECISIONS.md](docs/DECISIONS.md). Parser/grammar specifics live in [docs/PARSER_COMPATIBILITY.md](docs/PARSER_COMPATIBILITY.md); the pipeline's behavior and limits live in [docs/STATIC_ANALYSIS.md](docs/STATIC_ANALYSIS.md); graph rendering in [docs/GRAPH_VISUALIZATION.md](docs/GRAPH_VISUALIZATION.md); and persistence in [docs/PERSISTENCE.md](docs/PERSISTENCE.md).

## Design principles

1. **Local-first.** The application works with no account and no network. All repository data stays on the user's machine.
2. **AI-optional.** AI is an interface sitting at the edge of the system, disabled by default and driven only by user-supplied configuration.
3. **Read-only analysis.** Repositories are treated as hostile data. Nothing in them is executed or written back; dynamic references are parsed as text, never resolved by running code.
4. **Modular engines.** Scanning, language detection, parsing/extraction, resolution, graph construction, and persistence are separate layers with narrow contracts so engines can be added or replaced.
5. **Professional UX.** Long-running analysis is bounded, observable, and reported; the UI never blocks on an unbounded filesystem walk or an unbounded render.
6. **Test-driven quality.** Each engine layer has its own unit-testable boundary, with a fixture-based integration test over the full scan → analyze → graph path.

## The eight layers

| # | Layer | Responsibility | Status after M003 |
| --- | --- | --- | --- |
| 1 | Desktop Application Layer | Tauri window, React UI, navigation, repository selection, Inventory/Analysis/Graph workspace tabs, status including cache state, empty/loading/error states | Implemented; UI shell in M001, analysis view in M002, graph tab and cache status in M003 |
| 2 | Repository Scanner | Walk the selected tree with the `ignore` crate, honor gitignore, apply default excludes, skip symlinks, enforce size/count limits, canonicalize root | Implemented with unit tests in M001; re-used by analysis |
| 3 | Language Detection Engine | Map file extensions to language identifiers; produce per-language file/byte statistics | Implemented in M001 |
| 4 | Static Analysis Engine | Parse files into imports, exports, and symbols with pinned tree-sitter grammars; resolve specifiers against the in-memory inventory | Implemented for TypeScript, TSX, JavaScript, JSX in M002; other languages planned |
| 5 | Dependency Graph Engine | Turn analysis output into a deterministic directed graph keyed by normalized path / `external:<package>` id; project it into bounded React Flow data with a deterministic layered layout | Deterministic assembly implemented in M002; projection and layout in M003 (`src/lib/graphView.ts`) |
| 6 | Visualization Layer | Render the graph with `@xyflow/react`, provide node/edge selection, search, filters, details panel, pan/zoom, and a measured rendering budget | Implemented in M003 (`src/components/GraphView.tsx`); `@xyflow/react` 13.0.3 installed |
| 7 | Local Data Layer | Persist serialized analysis metadata in an app-data-dir SQLite database (`codeatlas.db`) with schema versioning, forward-only migrations, and a clear-cache action | Implemented in M003 (`src-tauri/src/storage/mod.rs`, `src-tauri/src/commands/storage.rs`) |
| 8 | Optional AI Integration Layer | Explanations and docs generation through a user-supplied endpoint/key | Interface defined; disabled by default; still no network calls |

### Layer boundaries

- Layers 2–5 and 7–8 are Rust-side. Layers 1 and 6 are TypeScript/React-side.
- Only layer 1 may invoke commands; only layer 8 may make network calls, and only when explicitly enabled.
- Layers 4–8 depend on the outputs of earlier layers, never on UI state.
- The scanner (layer 2) must never write to the repository it reads. Analysis re-runs the scanner rather than trusting a stale inventory from the UI.
- Layer 4 is split in code: `analysis/` (parser + engine), `resolver/` (specifier resolution), and `graph/` (layer 5 assembly). The `StaticAnalyzer` trait and `AnalyzerRegistry` keep it replaceable per language.
- The resolver works only on normalized repository-relative paths from the scan inventory; it performs no filesystem access of its own.
- Layer 5's projection is a pure function of the `DependencyGraph` plus filters; the renderer does not read graph arrays from the React Flow store, which avoids unnecessary re-renders.
- Layer 7 is behind the `AnalysisStore` trait; the UI does not depend on whether an analysis was freshly computed or loaded, and caching failures do not affect analysis.

## System diagram

```mermaid
graph TD
    subgraph FE["Frontend — React 19 + Vite 8 + TypeScript 5.9"]
        L1["1. Desktop Application Layer<br/>sidebar, repo selection, Inventory/Analysis/Graph tabs, status"]
        L6["6. Visualization Layer<br/>GraphView + graphView.ts projection/layout<br/>@xyflow/react 13.0.3 canvas, filters, details"]
        TC["TypeScript contracts<br/>src/types/contracts.ts"]
    end

    subgraph BE["Backend — Tauri 2.13 + Rust"]
        CMD["scan_repository command<br/>Result of ScanResult or AppError"]
        ACD["analyze_repository command<br/>Result of DependencyGraph or AppError"]
        STC["storage commands<br/>cache_analysis / load_cached_analysis / clear_analysis_cache"]
        L2["2. Repository Scanner<br/>ignore crate, default excludes, symlinks skipped, limits, canonicalized root"]
        L3["3. Language Detection Engine<br/>extension to language mapping"]
        L4["4. Static Analysis Engine<br/>tree-sitter parser + extraction, TS/TSX/JS/JSX"]
        L4B["4b. Resolver<br/>relative, extension, index, tsconfig aliases, external packages"]
        L5["5. Dependency Graph Engine<br/>deterministic BTreeSet/BTreeMap graph"]
        L7["7. Local Data Layer<br/>rusqlite, codeatlas.db in app data dir, schema v1 + migrations"]
        L8["8. Optional AI Integration Layer<br/>interface defined, disabled by default, opt-in"]
    end

    PICK["@tauri-apps/plugin-dialog<br/>open with directory:true"]

    L1 -->|"open directory"| PICK
    PICK -->|"selected path"| L1
    L1 -->|"invoke scan_repository path + options"| CMD
    CMD --> L2
    L2 --> L3
    L3 -->|"files + language stats"| CMD
    CMD -->|"ScanResult"| L1

    L1 -->|"auto-run after scan / re-run"| ACD
    ACD -->|"re-run scanner internally"| L2
    ACD -->|"inventory + root"| L4
    L4 -->|"FileAnalysis facts"| L4B
    L4B -->|"internal / external / unresolved / unsupported"| L5
    L5 -->|"DependencyGraph or user-readable AppError"| L1
    L1 --> L6

    L1 -->|"cache successful analysis"| STC
    STC --> L7
    STC -.->|"load_cached_analysis available;<br/>not wired to session restore"| L1

    TC -.->|"mirrors models.rs + analysis/mod.rs + graph/mod.rs"| CMD
    TC -.-> ACD
    ACD -.->|"opt-in only"| L8
```

## Shared contracts

These types are mirrored in `src-tauri/src/models.rs`, `src-tauri/src/analysis/mod.rs`, `src-tauri/src/graph/mod.rs` (Rust) and `src/types/contracts.ts` (TypeScript). Serialization is JSON across the Tauri IPC boundary. Any change must be made in both places. M001 scan contracts remain unchanged; M002 added the analysis and graph types below. M003 reuses the same `DependencyGraph` for rendering and caching; no new graph contract was introduced.

```ts
// M001 scan contracts (unchanged)
export interface ScanOptions { maxFileBytes: number; maxFiles: number; includeHidden: boolean; }
export interface FileRecord { path: string; language: string; sizeBytes: number; }
export interface LanguageStat { language: string; files: number; bytes: number; }
export interface ScanResult {
  root: string; scannedAt: string; files: FileRecord[]; languages: LanguageStat[];
  skipped: number; truncated: boolean; warnings: string[];
}

// M002 analysis contracts
export type SymbolKind = 'function' | 'class' | 'interface' | 'type' | 'enum' | 'variable' | 'module';
export interface SymbolRecord {
  path: string; name: string; kind: SymbolKind;
  line: number; column: number; exported: boolean;
}

export type ImportKind = 'default' | 'named' | 'namespace' | 'sideEffect' | 'reexport' | 'dynamic' | 'require';
export interface ImportRecord {
  source: string; names: string[]; line: number; column: number;
  kind: ImportKind; typeOnly: boolean;
}
export type ExportKind = 'named' | 'default' | 'reexport';
export interface ExportRecord { name: string; kind: ExportKind; line: number; }
export interface UnsupportedSource { expression: string; line: number; }

export interface FileAnalysis {
  path: string; language: string;
  imports: ImportRecord[]; exports: ExportRecord[]; symbols: SymbolRecord[];
  unsupported: UnsupportedSource[];
  parseFailed: boolean; parseError: string | null; truncated: boolean;
}

export type NodeKind = 'file' | 'module' | 'directory' | 'externalPackage';
export interface DependencyNode {
  id: string; label: string; kind: NodeKind; language: string; path: string | null;
}
export type EdgeKind = 'default' | 'named' | 'namespace' | 'sideEffect' | 'reexport' | 'dynamic' | 'require';
export interface DependencyEdge {
  from: string; to: string; specifier: string; kind: EdgeKind;
  typeOnly: boolean; line: number; column: number;
}
export interface UnresolvedImport { source: string; specifier: string; line: number; reason: string; }
export interface UnsupportedImport { source: string; specifier: string; line: number; reason: string; }
export interface ParseFailure { path: string; message: string; }
export interface ExternalDependency { package: string; importers: number; }

export interface AnalysisSummary {
  filesAnalyzed: number; filesSkipped: number; nodes: number; internalEdges: number;
  externalDependencies: number; unresolvedImports: number; unsupportedReferences: number;
  parseFailures: number; symbols: number; analysisDurationMs: number; truncated: boolean;
}
export interface DependencyGraph {
  root: string; nodes: DependencyNode[]; edges: DependencyEdge[];
  unresolved: UnresolvedImport[]; unsupported: UnsupportedImport[];
  external: ExternalDependency[]; parseFailures: ParseFailure[];
  symbols: SymbolRecord[]; summary: AnalysisSummary;
}
export interface AnalysisOptions {
  maxSourceBytes: number; maxFiles: number; maxEdges: number; includeTypeOnly: boolean;
}
export const DEFAULT_ANALYSIS_OPTIONS: AnalysisOptions = {
  maxSourceBytes: 1_000_000, maxFiles: 5_000, maxEdges: 100_000, includeTypeOnly: true,
};
```

Internal node identity is the normalized repository-relative path (forward slashes); external nodes use `external:<package>`. Every edge points from importer to dependency. Nodes, edges, unresolved/unsupported entries, parse failures, and symbols are deduplicated and sorted, so JSON output is deterministic except for `analysisDurationMs`. The graph view preserves these ids and directions exactly (see [docs/GRAPH_VISUALIZATION.md](docs/GRAPH_VISUALIZATION.md)).

Tauri command surface:

```text
scan_repository(path: string, options: ScanOptions) -> Result<ScanResult, AppError>
analyze_repository(path: string, options: AnalysisOptions) -> Result<DependencyGraph, AppError>
cache_analysis(graph: DependencyGraph) -> Result<(), AppError>
load_cached_analysis(root: string) -> Result<Option<DependencyGraph>, AppError>
clear_analysis_cache() -> Result<(), AppError>
```

`AppError` is serialized as a user-readable string. Repository picking happens in the frontend with `@tauri-apps/plugin-dialog`'s `open({ directory: true })`. `analyze_repository` re-runs the scanner internally so the analyzed inventory and returned paths always agree; the UI does not pass a previously cached `ScanResult`. The three storage commands are registered alongside the scan/analysis commands; the frontend wrappers live in `src/lib/tauri.ts`.

## Data flow: select → scan → analyze → resolve → graph → inspect/cache

1. **Select.** The user chooses a directory through the native dialog. The frontend receives a path and shows a pending state.
2. **Scan.** The frontend calls `scan_repository(path, options)` over Tauri IPC. The Rust scanner canonicalizes the root, walks it with `ignore` rules plus default excludes, includes hidden files only when requested, skips symlinks, and applies size/count limits. No file contents are read during scanning.
3. **Auto-run analysis.** After a successful scan the store calls `analyze_repository(path, analysisOptions)`; the command re-runs the scanner with default scan options, canonicalizes and validates the root again, and bounds the work (defaults: 1 MB per file, 5,000 files, 100,000 edges).
4. **Read safely.** The engine loads root-level `tsconfig.json` if present (for path aliases), then reads each supported source file with a canonical containment check, symlink rejection, size cap, and strict UTF-8 decoding. Unsupported languages are skipped; invalid UTF-8 and oversize files are reported as parse failures and do not stop other files.
5. **Parse and extract.** `TreeSitterAnalyzer` selects the pinned grammar for TypeScript, TSX, JavaScript, or JSX and walks the syntax tree for imports, re-exports, dynamic `import()`/`require()` with static string arguments, exports, and symbols. Syntax errors set `parseFailed` with a readable message but keep partial facts. Non-literal references are recorded as unsupported.
6. **Resolve.** The resolver matches specifiers against the in-memory inventory paths: relative normalization with lexical `.`/`..`, exact path first then extension candidates (`.ts`, `.tsx`, `.js`, `.jsx`, `.mjs`, `.cjs`, `.d.ts`) then `index.<ext>`, tsconfig `baseUrl`/`paths` aliases with `*`, root-relative files, and bare packages. Escaping the root is rejected; bare specifiers with no in-repository file become external packages, never missing local files.
7. **Assemble.** `GraphBuilder` inserts deduplicated, sorted nodes and importer→dependency edges, collects unresolved/unsupported references, parse failures, and a per-symbol inventory, then computes `AnalysisSummary`.
8. **Inspect (tabular).** The Analysis view shows summary metrics and the external package list, with tabbed sections for Dependencies, Unresolved, Parse failures, Symbols, and Dynamic/unsupported references. The Inventory tab retains the M001 file/language view.
9. **Inspect (graph).** The Graph view calls the pure `buildFlowGraph(analysis, filters)` projection, which applies filters, deduplicates, enforces 250-node/500-edge limits, and assigns deterministic left-to-right layered positions. The result feeds a memoized React Flow canvas with Controls and Background, node/edge selection, and an accessible details panel.
10. **Cache (optional).** On a successful analysis the store calls `cache_analysis(graph)`, writing the serialized `DependencyGraph` to `codeatlas.db` keyed by the repository root; a failure only changes a UI status label. `clear_analysis_cache()` removes all entries. `load_cached_analysis(root)` is implemented and exposed but is not yet wired into an automatic session-restore flow.

## Extension points

- **Trait-based analyzers (implemented for the JS family).** `StaticAnalyzer` exposes `name()`, `supports(language)`, and `analyze(&FileRecord, &str) -> Result<FileAnalysis, AppError>`; `AnalyzerRegistry` selects an implementation per language. Adding Python/Rust/Go means adding one analyzer plus a grammar and registering it — contracts and UI stay unchanged.
- **Grammar providers (implemented and pinned).** `tree-sitter` 0.27.2 with `tree-sitter-typescript` 0.23.2 and `tree-sitter-javascript` 0.25.0 are exact-pinned after the compatibility spike in `spikes/parser-compat/`. See [docs/PARSER_COMPATIBILITY.md](docs/PARSER_COMPATIBILITY.md). Grammars are coupled to node shapes; re-run the spike when versions change.
- **Graph backends (projection implemented; alternatives planned).** Layer 5 assembles deterministic ordered `BTreeMap`/`BTreeSet` data; layer 6 projects it to `@xyflow/react` with a custom pure layered layout instead of `dagre`/`elkjs`. `petgraph` and other renderers remain options for later without changing the contract shape.
- **Persistence backends (implemented for SQLite).** Layer 7 is behind the `AnalysisStore` trait (`put`, `get`, `clear`, `version`); `SqliteStore` is the current implementation. A different backend would not require UI changes. See [docs/PERSISTENCE.md](docs/PERSISTENCE.md).
- **AI providers (planned, opt-in).** Layer 8 accepts user-supplied endpoint and key configuration. The rest of the application must remain functional with the layer disabled.

## Security boundaries

- **IPC boundary.** The frontend is untrusted with respect to path handling: every path from the UI is validated and canonicalized in Rust before use.
- **Filesystem boundary.** Scanning is read-only and constrained to the canonicalized root; symlinks are not followed; `.git`, `node_modules`, virtual environments, and build directories are excluded by default; file size/count limits are enforced. Analysis re-checks canonical containment on each read, rejects symlinks, and enforces a per-file source byte cap.
- **Execution boundary.** No repository file, script, hook, or configuration is executed. `import()`/`require()` are recognized syntactically; non-literal arguments are recorded as unsupported, never evaluated or resolved by running code.
- **Network boundary.** Only layer 8 can make network calls, and only after explicit opt-in with user-supplied configuration. There is no default telemetry.
- **Display boundary.** `.env` and secret-like files are treated as sensitive and never displayed by default. Analysis reports paths, specifiers, symbols, and line/column locations — never source contents.
- **Render boundary.** The graph is built only from real `DependencyGraph` data; there are no fabricated dependencies and no repository code evaluation. Node/edge rendering is bounded (250 nodes / 500 edges) so a large analysis cannot produce an unbounded canvas.
- **Robustness boundary.** Oversize and invalid-UTF-8 files, syntax errors, and traversal attempts become user-readable parse failures; analysis continues with other files. Bounds are clamped in Rust regardless of UI input.
- **Persistence boundary.** Data is written only to `codeatlas.db` in the OS application data directory, never into the scanned repository. Only serialized `DependencyGraph` metadata is stored — no source contents, credentials, or secrets — and a cache failure never blocks analysis.

See [SECURITY.md](SECURITY.md) for the full policy and reporting instructions.

## What is not implemented yet

- Python, Rust, Go (and any other non-JS-family) analyzers.
- Cycle-aware layout optimization: nodes in cycles or unreachable from a root get a stable fallback column, not an optimized layout.
- Browser rendering FPS measurement: only projection + layout time has been measured; no browser frame-rate benchmark was run.
- Automatic session restore from the cache: `load_cached_analysis` exists but is not wired into startup. Cache invalidation beyond the root key is not implemented.
- Bundler/webpack alias resolution beyond tsconfig `paths`, and monorepo workspace resolution.
- Type-aware symbol resolution: re-export chains are represented as edges, not inlined, and name resolution is syntactic only.
- AI explanations, documentation generation, consent flow, and provider configuration.
- Release packaging and validated cross-platform CI; the workflow template is still unvalidated.
- Desktop-window end-to-end scan/analysis verification.

Mission 003 delivers bounded, deterministic static analysis, graph data and its interactive rendering, and an optional local cache, on top of the M001/M002 foundation. Everything listed above is a design, limitation, or proposal. See [ROADMAP.md](ROADMAP.md) for the current plan, [docs/GRAPH_VISUALIZATION.md](docs/GRAPH_VISUALIZATION.md) for rendering, [docs/PERSISTENCE.md](docs/PERSISTENCE.md) for storage, and [docs/STATIC_ANALYSIS.md](docs/STATIC_ANALYSIS.md) for detailed analysis behavior.

## Repository publication status (Mission 004 Phase 1)

Architecture is unaffected by publication, but the delivery state is: a local Git repository was initialized after inspection, reviewed source files were committed, and GitHub publication is **blocked** because the authenticated token cannot create repositories (`403 Resource not accessible by personal access token`). No remote, public repository, or release is claimed. Generated icons are reproduced by `npm install` (`scripts/generate-icons.mjs`) and are intentionally not staged; the Obsidian vault, databases, build outputs, and `.env` files are excluded.

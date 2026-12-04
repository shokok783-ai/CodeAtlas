# Local Persistence

Mission 003 adds an optional local cache for analysis results. It is local-first: all data stays on the user's machine, nothing is written into the scanned repository, and analysis works fully when caching is disabled or failing. Related reading: [ARCHITECTURE.md](../ARCHITECTURE.md), [STATIC_ANALYSIS.md](STATIC_ANALYSIS.md), [DECISIONS.md](DECISIONS.md) (ADR-007, ADR-013), [ROADMAP.md](../ROADMAP.md).

## Evaluation

| Option | Assessment |
| --- | --- |
| SQLite (`rusqlite` 0.43.0, bundled) | Chosen. Transactional, versioned, local file in the app data directory; fits the Rust-produced `DependencyGraph` contract. |
| localStorage / IndexedDB (web-side) | Rejected: weak integration with the Rust contract, browser-side size limits, and a separate storage model from the analysis engine. |
| Tauri store plugin | Rejected: simple JSON store with no schema or migrations. |
| Plain JSON files | Rejected: no transactions and no versioning path. |

The decision is recorded as **ADR-013**, which realizes the ADR-007 plan.

## Schema

- Database file: `codeatlas.db` in the OS application data directory (`app_data_dir()`), created on open.
- Schema version: **1**, tracked with `PRAGMA user_version` (`SCHEMA_VERSION = 1`).
- Table: `analysis_cache(root_key TEXT PRIMARY KEY NOT NULL, payload TEXT NOT NULL, created_at TEXT NOT NULL, schema_version INTEGER NOT NULL)`.
- Index: `analysis_cache_created_at` on `created_at`.
- `payload` is the JSON-serialized `DependencyGraph`; `root_key` is the repository root path supplied when caching.
- Writes use `INSERT ... ON CONFLICT(root_key) DO UPDATE`, so re-caching a root replaces its single row rather than duplicating it.

## Migration policy

- Migration is **forward-only and idempotent**: on open, `user_version` is read; version 0 creates the table and index and sets version 1 inside an immediate transaction.
- A stored schema version **newer than the supported version is rejected** with a user-readable error; it is never silently downgraded or overwritten.
- There is no downgrade path; future schema changes must add a forward migration step.

## Commands and frontend wiring

Tauri commands (registered alongside `scan_repository` / `analyze_repository`):

```text
cache_analysis(graph: DependencyGraph) -> Result<(), AppError>
load_cached_analysis(root: string) -> Result<Option<DependencyGraph>, AppError>
clear_analysis_cache() -> Result<(), AppError>
```

The Rust implementations live in `src-tauri/src/commands/storage.rs`; the store and trait live in `src-tauri/src/storage/mod.rs`. Frontend wrappers are in `src/lib/tauri.ts`.

Cache lifecycle in the UI: after a successful `analyze_repository`, `useAtlasStore` calls `cache_analysis` and sets a `cacheStatus` of `saving` → `saved` (or `error` on failure). The Analysis view shows `cache: <status>` and a **Clear cache** button wired to `clearCache()`. `load_cached_analysis` is implemented and exposed but is **not** wired into an automatic session-restore flow.

## What is stored, and what is not

Stored: only serialized `DependencyGraph` metadata — paths, counts, edges, symbols, unresolved/unsupported findings, parse failures, and summary values.

Not stored:

- No source file contents.
- No API credentials, tokens, or secrets.
- No repository files written or modified; the database lives only in the app data directory.

## Cache lifecycle

1. Analysis succeeds → the store serializes the returned `DependencyGraph` and writes it under the repository root key.
2. Caching failure → only `cacheStatus` changes to `error`; analysis results remain fully usable and no error is surfaced as an analysis failure.
3. A root can be re-cached at any time; the existing row is replaced.
4. `clear_analysis_cache()` deletes **all** entries.
5. Cache invalidation is keyed by repository root only; there is no content-hash or timestamp-based invalidation yet.

## Clear cache

The frontend **Clear cache** button calls `clearCache()` in the store, which invokes `clear_analysis_cache()` and resets the local cache status to `idle`. On failure the status becomes `error` and analysis is unaffected.

## Security

- Writes are confined to the OS application data directory; the scanned repository is never written to.
- Only graph metadata is persisted — never source contents, credentials, or secrets.
- The database is opened locally; no network calls and no telemetry are involved.
- A newer-than-supported schema is rejected, avoiding silent data corruption.
- Caching is optional and non-fatal: analysis works with the cache disabled or failing.

## Tests

Rust storage tests cover: schema creation/version (`open_creates_versioned_schema`), put/get/clear roundtrip (`put_get_and_clear_roundtrip`), replace without duplicates (`put_replaces_existing_entry_without_duplicates`), and rejection of a newer schema version (`rejects_newer_schema_version`). Frontend tests cover the persisted contract shape. Current pre-final-QA baseline: **46 Rust tests** (44 unit + 2 fixture-based integration) and **19 frontend Vitest tests** passing; final QA results are recorded in [CHANGELOG.md](../CHANGELOG.md) and [ROADMAP.md](../ROADMAP.md).

## Limitations

- No automatic session restore: `load_cached_analysis` exists but is not consumed by the store.
- Invalidation is root-key only; changes to file contents do not invalidate a cached entry automatically.
- Migrations are forward-only; there is no downgrade path.
- The cache stores the full serialized graph metadata (bounded by the analysis limits), not a compressed index.
- No browser end-to-end or desktop-window cache roundtrip was verified in this environment.

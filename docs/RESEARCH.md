# Library and Environment Research

Research baseline: December 2026. Versions below are the exact versions selected for CodeAtlas. They were checked against the npm registry, the crates.io API, and official Tauri documentation. Items in the "Planned" table are proposals only; they are not installed in Mission 001.

**Tooling note:** Context7 MCP returned `Invalid API key` in this environment. It could not be used for documentation verification. Verification therefore used official documentation at [v2.tauri.app](https://v2.tauri.app/), the npm registry API, and the crates.io API instead. This is an environment limitation, not a statement about Context7 itself.

## Verified environment (December 2026)

| Component | Version |
| --- | --- |
| OS | Windows 11 Home, build 26100 |
| Node.js | v24.21.0 |
| npm | 11.19.0 |
| corepack | 0.36.0 |
| bun | 1.4.5 |
| Python | 3.14.6 and 3.15.2 |
| Rust / Cargo | 1.100.0 |
| Git | 2.55.0.windows.3 |
| Visual Studio C++ build tools | 18 installed |
| WebView2 runtime | 158.0.4370.45 installed |
| Disk | ~79 GB free on `G:` |
| Network | npm registry and crates.io reachable |

## Desktop framework

| Choice | Version | Source | Why | Alternatives considered |
| --- | --- | --- | --- | --- |
| Tauri crate | 2.13.0 | [crates.io API](https://crates.io/api/v1/crates/tauri/2.13.0), [Tauri v2 docs](https://v2.tauri.app/) | Local-first, small binary, Rust backend for secure file scanning, uses the system WebView instead of bundling Chromium | **Electron rejected:** ~100+ MB bundle, bundled browser per install, larger memory footprint; cross-platform packaging is easier but the security/local-first trade-off favors Tauri. **Pure web app rejected:** cannot scan the local filesystem without a local server/agent. **Tauri 3.0.0-alpha.6 rejected:** not production-ready. |

`tauri` 2.13.0 declares a minimum Rust version of **1.92**; the installed 1.100.0 satisfies it.

## Frontend stack

| Choice | Version | Source | Why |
| --- | --- | --- | --- |
| React | 19.3.1 | [npm registry](https://registry.npmjs.org/react/19.3.1) | Modern component model and broad ecosystem; required by React Flow 13 |
| TypeScript | 5.9.3 | [npm registry](https://registry.npmjs.org/typescript/5.9.3) | Type safety across contracts; pinned below 6.1 for typescript-eslint compatibility (see caveats) |
| Vite | 8.4.1 | [npm registry](https://registry.npmjs.org/vite/8.4.1) | Fast dev server and build for the frontend shell |
| `@vitejs/plugin-react` | 6.3.1 | [npm registry](https://registry.npmjs.org/@vitejs/plugin-react/6.3.1) | React integration for Vite; version requires Vite 8.x |
| `@xyflow/react` (React Flow) | 13.0.3 | [npm registry](https://registry.npmjs.org/@xyflow/react/13.0.3) | Selected for the planned architecture view; **not installed in M001** because M001 has no graph to render |
| Zustand | 5.1.0 | [npm registry](https://registry.npmjs.org/zustand/5.1.0) | Lightweight UI state without a heavy framework |
| Vitest | 5.1.2 | [npm registry](https://registry.npmjs.org/vitest/5.1.2) | Unit testing aligned with Vite; supports Vite 8 |
| ESLint | 10.16.0 | [npm registry](https://registry.npmjs.org/eslint/10.16.0) | Linting for TypeScript/React code |
| typescript-eslint | 8.74.0 | [npm registry](https://registry.npmjs.org/typescript-eslint/8.74.0) | TypeScript-aware lint rules; peer constraint drove the TypeScript pin |

## Tauri JS and Rust dependencies

| Package | Version | Source | Role |
| --- | --- | --- | --- |
| `@tauri-apps/api` | 2.13.0 | [npm registry](https://registry.npmjs.org/@tauri-apps/api/2.13.0) | Frontend `invoke` bridge |
| `@tauri-apps/plugin-dialog` | 2.9.0 | [npm registry](https://registry.npmjs.org/@tauri-apps/plugin-dialog/2.9.0) | Native directory picker |
| `tauri-plugin-dialog` (Rust) | 2.9.0 | [crates.io API](https://crates.io/api/v1/crates/tauri-plugin-dialog/2.9.0) | Rust side of the dialog plugin; requires Rust >= 1.94 |
| `ignore` | 0.4.35 | [crates.io API](https://crates.io/api/v1/crates/ignore/0.4.35) | Gitignore-aware, fast recursive file walking |
| `serde` | 1.0.229 | [crates.io API](https://crates.io/api/v1/crates/serde/1.0.229) | Contract serialization |
| `serde_json` | 1.0.154 | [crates.io API](https://crates.io/api/v1/crates/serde_json/1.0.154) | JSON payloads over IPC |
| `thiserror` | 2.0.21 | [crates.io API](https://crates.io/api/v1/crates/thiserror/2.0.21) | User-readable error types |
| `tauri-build` | 2.8.0 | [crates.io API](https://crates.io/api/v1/crates/tauri-build/2.8.0) | Build-time Tauri config/codegen (requires Rust >= 1.92) |
| `chrono` | 0.4.45 | [crates.io API](https://crates.io/api/v1/crates/chrono/0.4.45) | RFC 3339 scan timestamps |
| `dunce` | 1.0.5 | [crates.io API](https://crates.io/api/v1/crates/dunce/1.0.5) | Windows canonical paths without the `\\?\` prefix |

`tokio` 1.54.1 was evaluated but is **not a direct dependency**: Mission 001 commands are synchronous, and Tauri supplies its own runtime. It can be added when async analyzers are introduced.

## Planned dependencies (not installed in M001)

| Package | Version | Source | Purpose | Status |
| --- | --- | --- | --- | --- |
| `rusqlite` | 0.43.0 | [crates.io API](https://crates.io/api/v1/crates/rusqlite/0.43.0) | Local SQLite persistence (layer 7) | Planned |
| `petgraph` | 0.8.3 | [crates.io API](https://crates.io/api/v1/crates/petgraph/0.8.3) | Directed dependency graphs (layer 5) | Planned |
| `tree-sitter` | 0.27.2 | [crates.io API](https://crates.io/api/v1/crates/tree-sitter/0.27.2) | Syntax parsing (layer 4) | Planned |
| `tree-sitter-typescript` | 0.23.2 | [crates.io API](https://crates.io/api/v1/crates/tree-sitter-typescript/0.23.2) | TypeScript grammar | Planned; compatibility check required |
| `tree-sitter-javascript` | 0.25.0 | [crates.io API](https://crates.io/api/v1/crates/tree-sitter-javascript/0.25.0) | JavaScript grammar | Planned; compatibility check required |
| `tree-sitter-python` | 0.25.0 | [crates.io API](https://crates.io/api/v1/crates/tree-sitter-python/0.25.0) | Python grammar | Planned; compatibility check required |
| `tree-sitter-rust` | 0.24.2 | [crates.io API](https://crates.io/api/v1/crates/tree-sitter-rust/0.24.2) | Rust grammar | Planned; compatibility check required |
| `tree-sitter-go` | 0.25.0 | [crates.io API](https://crates.io/api/v1/crates/tree-sitter-go/0.25.0) | Go grammar | Planned; compatibility check required |

## Compatibility caveats

1. **TypeScript 5.9.3 vs TypeScript 7.0.2.** TypeScript 7.0.2 is deliberately not selected: `typescript-eslint` 8.74.0 declares a peer range of `typescript >=4.8.4 <6.1.0`, so TS 7 would break linting. Revisit only when the lint toolchain explicitly supports it.
2. **Tree-sitter core 0.27.2 vs older grammars.** The proposed grammar versions predate the core release. A compatibility spike is an open item for Mission 002; do not assume the versions compose. Record a grammar/core compatibility matrix before adding any parser.
3. **Tauri 3 alpha rejected.** `3.0.0-alpha.6` is not production-ready. The project targets Tauri 2.13.0 stable until a stable 3.x is available and evaluated.
4. **Rust minimum versions.** `tauri` 2.13.0 requires Rust >= 1.92; `tauri-plugin-dialog` 2.9.0 requires Rust >= **1.94**. The installed 1.100.0 satisfies both. Lower toolchains must be upgraded before building.
5. **Vite/plugin alignment.** `@vitejs/plugin-react` 6.3.1 declares a `vite ^8.0.0` peer and Vitest 5.1.2 accepts Vite 8.x; the selected versions are aligned. Peer dependencies should be rechecked if any of the three is upgraded.
6. **CI not validated.** The proposed GitHub Actions workflow in [.github/workflows/ci.yml](.github/workflows/ci.yml) is a template only; it has not been run in this environment.

## Source index

- Tauri v2 documentation: https://v2.tauri.app/
- npm registry API (per-version metadata): `https://registry.npmjs.org/<package>/<version>`
- crates.io API (per-version metadata): `https://crates.io/api/v1/crates/<crate>/<version>`

All version metadata in this document was read from those endpoints during Mission 001. No dependency versions were guessed.

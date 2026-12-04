# Contributing to CodeAtlas

Thanks for helping build a tool that makes codebases understandable. CodeAtlas is pre-1.0 and in active foundation work; contributing means working carefully at the boundaries between Rust and TypeScript and keeping the local-first, security-first promises intact.

By participating you agree to abide by our [Code of Conduct](CODE_OF_CONDUCT.md). Please read it before opening an issue or pull request.

## Development setup

Verified development environment (December 2026): Windows 11 Home (build 26100), Node.js v24.21.0, npm 11.19.0, Rust/Cargo 1.100.0 (the dialog plugin requires >= 1.94), Git 2.55, WebView2 runtime, and Visual Studio C++ build tools. macOS and Linux are intended targets but are not yet validated here.

1. Clone the repository and change into `codeatlas`.
2. Install frontend dependencies:

   ```powershell
   npm install
   ```

3. Install the Rust toolchain via [rustup](https://rustup.rs/) if needed, then ensure the Tauri system prerequisites for your OS are present (see [v2.tauri.app](https://v2.tauri.app/start/prerequisites/)).
4. Run the app in development mode:

   ```powershell
   npm run tauri dev
   ```

5. Before every PR, run the full local check set:

   ```powershell
   npm run lint
   npm run typecheck
   npm test
   npm run build
   cargo test --manifest-path src-tauri/Cargo.toml
   ```

## Repository conventions

- Branch from the current default branch using a short prefix: `mission/` for mission-scoped work, `feat/`, `fix/`, `docs/`, `refactor/`, or `chore/`. Example: `feat/graph-extraction`.
- Use [Conventional Commits](https://www.conventionalcommits.org/) messages: `feat: ...`, `fix: ...`, `docs: ...`, `test: ...`, `refactor: ...`, `chore: ...`. Keep the subject under ~72 characters and explain *why* in the body when it is not obvious.
- Keep commits atomic; separate a behavior change from its formatting or documentation.
- Do not commit generated artifacts, build output, dependency folders, or local secrets.

## Testing requirements

- Any new Rust logic needs unit tests (`cargo test --manifest-path src-tauri/Cargo.toml`). Scanner changes must cover gitignore handling, default excludes, symlinks, size/count limits, and path canonicalization.
- Any new frontend logic needs Vitest coverage (`npm test`). UI state changes should test store/state transitions rather than brittle DOM snapshots.
- Bug fixes must include a regression test that fails before the fix.
- Contract changes require updating both `src-tauri/src/models.rs` and `src/types/contracts.ts` together, with tests where serialization is involved.
- Tests must never depend on network access or a model provider. The AI layer is opt-in and is not exercised by the default test suite.
- Never weaken a check to make CI pass: no skipped tests, deleted assertions, or suppression comments without an explicit, reviewed justification.

## Pull request process

1. Open an issue first for non-trivial changes so scope and design can be agreed before code is written.
2. Keep PRs focused and small; link the issue and describe what changed, why, how it was tested, and any intentional non-goals.
3. Confirm the local check set above passes, and note any checks that could not be run.
4. Update documentation in the same PR when behavior, architecture, security posture, or public contracts change.
5. A maintainer review is required before merge. Resolve review threads explicitly; do not merge on an unreviewed approval.
6. For changes that affect analysis behavior or security boundaries, include a short "Security impact" section in the PR description.

**AI-generated contributions:** tooling may be used, but AI-generated code, documentation, or PR descriptions must be reviewed and understood by the human submitting them. Do not open a PR whose content you have not personally checked. Attribution to tools is welcome; responsibility stays with the contributor.

## Security reports

Do not file public issues for security vulnerabilities. Follow [SECURITY.md](SECURITY.md) to report them privately.

## License

By contributing, you agree that your contributions are licensed under the [Apache License 2.0](LICENSE).

# Security Policy

CodeAtlas analyzes repositories that may be untrusted. Our core promise is simple: **we read files, never execute them, and never send them anywhere without your explicit opt-in.**

## Supported versions

| Version / line | Supported |
| --- | --- |
| Mission 001 foundation (pre-1.0, under active development) | Yes — current development line |
| Pre-M001 prototypes or ad-hoc snapshots | No |
| Any future tagged release | Assessed at release time |

Security fixes land on the current development line. There are no archived release branches yet.

## Reporting a vulnerability

Please **do not open a public issue** for a security problem.

- Preferred: open a **private security advisory** in this repository (GitHub *Security → Report a vulnerability*). This keeps details out of the public tracker until a fix is available.
- Alternative: email the maintainer at **`security@codeatlas.invalid`**. This is a placeholder address and must be replaced with a real monitored mailbox before public launch.
- For code-of-conduct violations (harassment, not vulnerabilities), use the reporting channel described in [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md).

Include the version/commit, platform, reproduction steps, and the potential impact. You should receive an acknowledgement within a reasonable timeframe; we will coordinate disclosure and credit with you.

## Threat model: analyzing untrusted repositories

The untrusted input is the repository tree selected by the user: filenames, file contents, ignore files, symlinks, and nested directories. The scanner is a read-only parser, not a runtime. The following controls are required by the architecture; items marked **M001** are implemented in the foundation scanner, items marked **Planned** are design commitments for later missions.

### Enforced by default

- **No repository code execution.** CodeAtlas does not run build scripts, package-manager hooks, Git hooks, tests, installers, binaries, or dynamic configuration found in a repository. **M001**
- **Default exclusions.** `.git`, `node_modules`, virtual environments (for example `.venv`, `venv`, `env`), and build output directories (`target`, `dist`, `build`, and equivalents) are excluded from scanning by default. Gitignore rules are respected via the `ignore` crate. **M001**
- **Symlinks are skipped.** Symbolic links are not followed, preventing traversal outside the chosen root and cycles through linked trees. **M001**
- **Path traversal protection.** The selected root is canonicalized before scanning, and resulting paths are constrained to that root. Requests that resolve outside it are rejected. **M001**
- **Bounded work.** Maximum file size and maximum file count are enforced so a hostile or enormous tree cannot exhaust memory or stall the UI; truncation is reported in `ScanResult.truncated` rather than happening silently. **M001**
- **No automatic upload.** There is no telemetry, sync, or cloud service. Repository source code is never transmitted by the scanner. **M001**
- **Sensitive files are never displayed by default.** `.env` and other secret-like files are treated as sensitive. M001 has no file-content viewer at all; later missions must keep such files hidden by default and require an explicit user action to reveal them. **M001 policy / Planned detection**
- **Opt-in AI only.** The AI integration layer exists as an interface, is disabled by default, makes no network calls in M001, and uses only an endpoint and key supplied by the user when explicitly enabled. **M001 interface / Planned implementation**

### Planned hardening

- Secret detection and redaction before any content is shown or sent to a model.
- Per-engine capability scoping so analyzers receive the minimum data they need.
- Audit logging of which repository and which external endpoint (if any) were used.

## Data handling

Scan results stay local. They describe paths, languages, sizes, and counts — not source contents in M001. Local persistence is planned and will live in the application data directory, never inside the scanned repository. Any persisted index must remain readable only by the local user account.

## Notes for reviewers

When changing the scanner or adding an analysis engine, check that:

1. No new code path can execute repository content.
2. No new code path can write into the scanned repository.
3. Exclusions, symlink handling, canonicalization, and limits still hold.
4. No new network call is unconditional; anything outbound is opt-in and documented.
5. Tests cover hostile inputs (symlink loops, very large files, `../` path components, nested `.git` directories).

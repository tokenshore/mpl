# AGENTS.md

MPL adds typed contracts (STypes), quality measurement (QoM) and audit trails to AI agent and MCP traffic, through a Rust proxy, a CLI and Python/TypeScript SDKs.

## Commands

Rust (from `.github/workflows/ci.yaml`):

- Format check: `cargo fmt --all -- --check`
- Lint: `cargo clippy --all-targets --all-features -- -D warnings`
- Build: `cargo build --workspace --all-features`
- Test: `cargo test --workspace --all-features`
- Audit: `cargo audit` (accepted advisories are listed with reasons in `.cargo/audit.toml`)
- Registry: `cargo build --release --package mplx`, then `./target/release/mpl lint --registry ./registry` and `./target/release/mpl conformance --registry ./registry --verbose`

Python SDK (in `python/`, as CI runs it):

- `uv venv && uv pip install maturin pytest pytest-asyncio && uv run maturin develop`
- `uv run python -m pytest mpl_sdk/tests/ -v`

TypeScript SDK (in `typescript/`, not run in CI yet): `npm ci`, `npm run typecheck`, `npm test`, `npm run build`.

Docker: `docker build .`

Known CI breakage: every workflow references `dtolnay/rust-action`, which does not exist, and the Docker build fails on excluded bench files (#2). Until that is fixed, run the commands above locally.

## Project layout

- `crates/mpl-protocol`: core library (STypes, envelopes, validation, hashing, QoM, policy)
- `crates/mpl-proxy`: sidecar proxy between agents and MCP/A2A servers
- `crates/mplx`: the `mpl` CLI (published to crates.io as `mplx`)
- `crates/mpl-registry-api`: REST service for SType discovery
- `crates/mpl-python`: PyO3 bindings, built by maturin into `mpl_sdk._mpl_core`
- `crates/mpl-bench`: QoM benchmark harness (research, not shipped)
- `python/`: Python SDK (`mpl_sdk`, tests in `mpl_sdk/tests/`)
- `typescript/`: TypeScript SDK (`src/`, vitest tests in `tests/`)
- `registry/`: SType schemas, tool definitions and QoM profiles, checked by `mpl lint` and `mpl conformance`
- `docs/`: design notes; `documentation/`: MkDocs site
- `examples/`, `helm/`, `Dockerfile`, `docker-compose.yaml`: demos and deployment

## Conventions

- Commits follow Conventional Commits, `<type>(<scope>): <description>` (see `documentation/docs/community/contributing.md`). Note that the "Code Structure" section there lists crate names that no longer exist; use the layout above.
- Rust error types are defined with `thiserror`; the proxy, registry API and CLI also use `anyhow`.
- Keep the Python and TypeScript SDKs consistent: same error codes (for example `E-SCHEMA-FIDELITY`, `E-QOM-BREACH`) and the same public names where possible.
- Changes to files in `registry/` must pass `mpl lint` and `mpl conformance`.
- Versioning follows `RELEASE.md` (SemVer; the workspace version lives in the root `Cargo.toml`).

## What not to touch

- `.github/workflows/release.yaml` and `RELEASE.md`: publishing needs maintainer secrets.
- Lockfiles (`Cargo.lock`, `python/uv.lock`, `typescript/package-lock.json`, `examples/*/uv.lock`): only change them when your PR needs a dependency change. Bulk dependency updates are tracked in #3.
- `.cargo/audit.toml`: adding an ignore needs maintainer review.
- Package names and registry metadata in `python/pyproject.toml` and `typescript/package.json`: publishing names are still being decided (#4).
- README claims and install instructions: open an issue instead.
- Security problems: never open a public issue or PR. Report them privately from the repository's **Security** tab, then **Report a vulnerability**.

## Picking work

- Look for issues labelled `agent-ready`: https://github.com/tokenshore/mpl/issues?q=is%3Aissue+is%3Aopen+label%3Aagent-ready
- Project board: https://github.com/orgs/tokenshore/projects/1
- Comment on the issue to claim it before starting. One issue per PR.
- Run the relevant format, lint and test commands above before opening a PR, and say in the PR what you ran.

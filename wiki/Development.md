# Development

## Build & Test

```sh
# Standard build
cargo build
cargo build --release   # produces target/release/sigmaos-update

# All tests (unit + integration + property-based)
cargo test

# Integration tests with mock mirror
SIGMAOS_MIRROR_BIN=tests/mock_mirror.sh cargo test

# Lint
cargo clippy -- -D warnings

# Format
cargo fmt
cargo fmt --check   # for CI
```

## Contribution Workflow

- Single `main` branch.
- Feature branches only for work that needs tests; merge after CI is green.
- Every commit must pass `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test`.
- No `unsafe` code — the crate enforces `#![forbid(unsafe_code)]`.
- No hardcoded secrets; use env vars or a secret manager.
- GPL-3.0-or-later; SigmaOS identity only.

## AI-Agent Rules

**Domain:** rolling-release update management for SigmaOS (channel/pocket model,
atomic state persistence, structured logging, mirror probing).

**Principles:**
- `#![forbid(unsafe_code)]` — no exceptions.
- Use `tracing::` macros, never `log::` or `env_logger`. Log filter via `SIGMAOS_LOG`.
- Atomic writes for all state/config files (`write_atomic`).
- Env-var overrides for all external binaries (`SIGMAOS_MIRROR_BIN`, `SIGMA_PKG_BIN`, `SIGMAOS_UPDATE_SERVER`) and for the config/state directory (`SIGMAOS_CONFIG_DIR`).
- Do not log `package_url`, signing key material, or any value from env vars that could contain credentials.
- Match existing code style; no unrequested refactors.

**Current status:** 42 tests passing (31 unit, 7 integration, 4 property-based); `cargo build --release` produces `sigmaos-update`.

**Known Gaps:**
- GPG/ed25519 cryptographic package verification (currently only checks non-empty signature string).
- Delta updates (currently downloads full packages).
- GUI notifier integration beyond `notify-send`.
- btrfs snapshot integration for rollback (currently only swaps a version string).
- `sigmaos-mirror apply` integration (currently only probes mirrors).
- Existing GitHub release tags should be removed (rolling-release model; no tags).

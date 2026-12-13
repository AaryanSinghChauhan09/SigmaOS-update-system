# Development Guide

## Build & Test

```sh
# Build the binary
cargo build --release
# Binary produced at: target/release/sigmaos-update

# Run all tests (unit + integration + property)
cargo test --all

# Run with mock mirror for integration tests
SIGMAOS_MIRROR_BIN=tests/mock_mirror.sh cargo test --all

# Check formatting
cargo fmt --check

# Run clippy (lint)
cargo clippy -- -D warnings

# Run with verbose logging
SIGMAOS_LOG=debug sigmaos-update check
```

## Contribution Workflow

- All work targets `main` directly.
- Feature branches are used only for tested new features; merge after CI passes.
- Never create GitHub release tags — SigmaOS uses a rolling-release model.
- Every PR must pass: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test --all`.
- Tests follow the AAA pattern (Arrange / Act / Assert) and FIRST properties.
- Property tests use `proptest` with at least 256 iterations.

## AI-Agent Rules

**Domain:** Rolling-release package update management for SigmaOS.

**Principles:**
- Single responsibility: this component manages update state and applies packages; it does not manage system configuration, boot, or mirror selection.
- Atomic writes for all state files (`0600`) and config files.
- All external binary calls use env-var overrides (`SIGMAOS_MIRROR_BIN`, `SIGMA_PKG_BIN`, `SIGMAOS_UPDATE_SERVER`).
- No plaintext credentials, tokens, or signing key material in any file.
- All user-facing output uses SigmaOS identity only.
- `#![forbid(unsafe_code)]` at crate root.

**Current Status:**
- 41 tests passing (21 unit, 5 integration, 4 property, rest in modules).
- Atomic writes implemented for state (0600) and config.
- `tracing`-based structured logging controlled by `SIGMAOS_LOG`.
- JSON output on `check --json` and `status --json`.
- Pre-update mirror probe via `SIGMAOS_MIRROR_BIN`.
- Systemd timer and service in `dist/`.
- CI pipeline in `.github/workflows/ci.yml`.

**Known Gaps (do not resolve without product sign-off):**
- GPG / minisign cryptographic package verification is not implemented; `verify_package` only checks non-empty signature and archive.
- Delta updates are not supported; every update downloads a full package archive.
- No GUI notifier beyond best-effort `notify-send`.
- No btrfs snapshot integration before applying updates.
- `sigmaos-mirror apply` integration after probe is not wired.
- Existing GitHub release tags (if any) should be removed to match the rolling-release model; this is a GitHub UI action outside this spec.

**Future Development Guidance:**
- When adding a new subcommand, add `--json` output from the start.
- Any new state field must use `#[serde(default)]` to maintain forward compatibility.
- New external binary calls must use env-var overrides and have mock-based tests.
- Property tests are required for any new serialisation type.

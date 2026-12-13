# AI-Agent Status — SigmaOS Update System

## Domain

Rolling-release update management for SigmaOS. This component manages
channel-based update checking, package download, verification, installation,
and rollback. It is **not** an init system or first-boot tool.

## Rules for AI Agents

- `#![forbid(unsafe_code)]` — no exceptions, ever.
- Use `tracing::` macros only. Never use `log::`, `env_logger`, or `println!` for diagnostics.
- Log filter is controlled by `SIGMAOS_LOG` env var.
- All state/config writes must go through `atomic::write_atomic`.
- External binary paths must be overridable via env vars (`SIGMAOS_MIRROR_BIN`, `SIGMA_PKG_BIN`, `SIGMAOS_UPDATE_SERVER`); the config/state directory is overridable via `SIGMAOS_CONFIG_DIR`.
- Never log `package_url`, signing key material, or any value from env vars that could contain credentials.
- Match existing code style. No unrequested refactors.
- All changes must pass `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test` before commit.
- Push to `main` only. No release tags (rolling-release model).

## Current Capabilities

| Capability | Implemented |
|---|---|
| Atomic state writes (0o600) | ✅ |
| Atomic config writes (0o644) | ✅ |
| Corrupt-state recovery | ✅ |
| `tracing`-based structured logging | ✅ |
| JSON output for `check` and `status` | ✅ |
| Pre-update mirror probe | ✅ |
| Systemd unit files | ✅ |
| Integration tests (mockito) | ✅ |
| Property-based tests (proptest, 256 cases) | ✅ |
| CI pipeline | ✅ |
| Cryptographic package verification | ❌ |
| Delta updates | ❌ |
| btrfs snapshot rollback | ❌ |

## Component Relationships

- **Consumes:** `SigmaOS-mirror` (mirror probe binary)
- **Consumed by:** `SigmaOS-first-boot`, `SigmaOS-build-system`

# Changelog

> SigmaOS uses a rolling-release model; no version tags are created.

## [0.2.0] - 2026-12-10

### Added
- `src/atomic.rs`: atomic write helper (`write_atomic`) with permission setting and `.tmp` cleanup on failure
- `src/mirror.rs`: pre-update mirror probe via `SIGMAOS_MIRROR_BIN` env-var override; 30-second timeout; `Probed`/`Skipped` outcome enum
- `--json` flag for `check` and `status` subcommands
- `check_to_json` and `status_to_json` serialisers on `UpdateManager`
- `tracing` / `tracing-subscriber` structured logging; controlled by `SIGMAOS_LOG` env var
- `info!` spans at the start of `check_updates`, `update_system`, `rollback`, and `rollback_to_previous`
- `dist/sigmaos-update.service` and `dist/sigmaos-update.timer` systemd unit files
- `tests/mock_mirror.sh` stub (exits 0) for mirror probe tests
- Integration tests in `tests/integration.rs`
- Property-based tests in `tests/prop_tests.rs` (256 cases each)
- `.github/workflows/ci.yml`: fmt, clippy, build, test, audit jobs

### Changed
- `save_state` uses `write_atomic` with mode `0o600`
- `save_config` uses `write_atomic` with mode `0o644`
- `load_state` returns `UpdateState::default()` on missing or corrupt file
- Package name: `sigmaos-update`; version: `0.2.0`; `[[bin]]` section added
- All `log::` calls replaced with `tracing::` macros

### Fixed
- Binary name: `cargo build --release` now produces `target/release/sigmaos-update`

## [0.1.0] - 2026-12-02

### Added
- Initial SigmaOS update system component

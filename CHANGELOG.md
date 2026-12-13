# Changelog

> SigmaOS uses a rolling-release model; no version tags are created.

## [0.2.0] - 2026-12-10

### Added
- `src/atomic.rs`: atomic write helper (`write_atomic`) with permission setting and `.tmp` cleanup on failure
- `src/mirror.rs`: pre-update mirror probe via `SIGMAOS_MIRROR_BIN` env-var override; 30-second timeout; `Probed`/`Skipped` outcome enum
- `--json` flag for `check` and `status` subcommands (task 5)
- `check_to_json` and `status_to_json` serialisers on `UpdateManager`
- `tracing` / `tracing-subscriber` structured logging; controlled by `SIGMAOS_LOG` env var
- `info!` spans at the start of `check_updates`, `update_system`, `rollback`, and `rollback_to_previous`
- `dist/sigmaos-update.service` and `dist/sigmaos-update.timer` systemd unit files
- `tests/mock_mirror.sh` stub (exits 0) for mirror probe tests
- Integration tests in `tests/integration.rs` (mockito mock server, atomic state, corrupt-state recovery, JSON output)
- Property-based tests in `tests/prop_tests.rs` (sort order, state JSON round-trip, config TOML round-trip, pocket stability) — 256 cases each
- `.github/workflows/ci.yml`: fmt, clippy, build, test, audit jobs with Cargo registry caching
- `SIGMAOS_UPDATE_SERVER` env-var override for integration tests (no real network needed)
- `proptest = "1"` dev-dependency

### Changed
- `save_state` now uses `write_atomic` with mode `0o600`
- `save_config` now uses `write_atomic` with mode `0o644`
- `load_state` returns `UpdateState::default()` on missing or corrupt state file (logs `warn!`); corrupt file is not overwritten
- `Cargo.toml`: package name changed to `sigmaos-update` (kebab-case); version bumped to `0.2.0`; `[[bin]]` section added; `env_logger` removed
- All `log::` macro calls replaced with `tracing::` macros throughout

### Fixed
- Binary name: `cargo build --release` now produces `target/release/sigmaos-update`

## [0.1.0] - 2026-12-02

### Added
- Initial SigmaOS update system component

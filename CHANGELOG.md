# Changelog

> SigmaOS uses a rolling-release model; no version tags are created.
> This file tracks notable changes by version label.
> All dates are approximate; HEAD of `main` is always current.

## [0.2.0] - 2026-12-15

### Added
- `src/atomic.rs`: atomic write helper (`.tmp` + rename + mode 0600) for all state/config files
- `src/mirror.rs`: pre-update mirror probe via `SIGMAOS_MIRROR_BIN` env override
- `tracing` + `tracing-subscriber` for structured logging controlled by `SIGMAOS_LOG`
- `--json` flag on `check` and `status` subcommands
- `dist/sigmaos-update.timer` and `dist/sigmaos-update.service` systemd unit files
- Integration tests (`tests/integration.rs`) with `mockito` for HTTP mocking
- Property tests (`tests/prop_tests.rs`) with `proptest` (256 iterations)
- `.github/workflows/ci.yml` with fmt, clippy, build, test, audit jobs
- Full wiki (`wiki/`) with Home, Architecture, Development, Channels, Rollback, Systemd-Integration, Changelog pages
- Updated `COMPONENT.toml` with `[dependencies]`, `[capabilities]`, `[cross_references]`
- `STATUS.md` and `AI-AGENT-STATUS.md` for update-system domain

### Changed
- `Cargo.toml`: name → `sigmaos-update`, version → `0.2.0`, added explicit `[[bin]]` section
- Replaced `env_logger` with `tracing`; log level controlled by `SIGMAOS_LOG`
- `save_state` and `save_config` now use atomic writes
- `load_state` returns `UpdateState::default()` on corrupt file without overwriting
- `fetch_updates` reads `SIGMAOS_UPDATE_SERVER` env for server base URL
- `update_system` calls mirror probe before downloading

### Removed
- `env_logger`, `anyhow`, `notify` unused dependencies

## [0.1.0] - 2026-12-02

### Added
- Initial SigmaOS update system component
- `check` / `update` / `rollback` / `status` / `config` CLI (clap)
- Channel model (`stable`/`beta`/`nightly`) mapped onto release-pocket names
- Update state + config persistence under `~/.config/sigmaos/`
- `UpdateNotifier` hook for desktop notifications

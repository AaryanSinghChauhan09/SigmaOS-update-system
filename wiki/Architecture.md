# Architecture

## Module Overview

```
src/
├── main.rs        — CLI (clap): Check, Update, Rollback, Status, Config
├── lib.rs         — crate root; re-exports public types
├── updater.rs     — UpdateManager: check, update, rollback, status, config
├── atomic.rs      — write_atomic: temp-write + rename + chmod
├── mirror.rs      — probe_mirrors: pre-update mirror health check
├── channel.rs     — UpdateChannel enum + pocket mapping
├── error.rs       — UpdateError thiserror enum
├── notifier.rs    — UpdateNotifier: best-effort notify-send wrapper
└── support.rs     — SupportSchedule / SupportWindow
```

## Update Flow

```mermaid
flowchart TD
    A[CLI: sigmaos-update update] --> B[update_system]
    B --> C[probe_mirrors]
    C -->|Probed| D[check_updates]
    C -->|Skipped| D
    D --> E[fetch_updates via HTTP]
    E --> F{updates?}
    F -->|none| G[return Ok]
    F -->|some| H[sort_updates_ascending]
    H --> I[apply_update loop]
    I --> J[download_package]
    J --> K[verify_package]
    K --> L[install_package]
    L --> M[update_version]
    M --> N[save_state atomic]
    N --> O[notify_update]
```

## State & Config Persistence

```mermaid
flowchart LR
    A[save_state] -->|write_atomic 0o600| B[update-state.json]
    C[save_config] -->|write_atomic 0o644| D[update.toml]
    E[load_state] -->|missing → default| F[UpdateState]
    E -->|corrupt → warn + default| F
```

## Design Decisions

| Decision | Rationale |
|---|---|
| Atomic writes (`write_atomic`) | Prevents half-written state files on crash or power loss |
| `tracing` over `log` | Structured fields; `SIGMAOS_LOG` env-filter; composable with other SigmaOS components |
| `SIGMAOS_MIRROR_BIN` env override | Lets tests inject a mock binary without touching PATH |
| `SIGMAOS_UPDATE_SERVER` env override | Integration tests run on loopback (mockito); no real network needed |
| `pub(crate)` → `pub` on `save_state`/`load_state` | Required for integration tests in `tests/` |
| `proptest` with 256 cases | Finds edge cases in sort order and round-trip serde that random spot-checks miss |

## Environment Variable Reference

| Variable | Default | Module |
|---|---|---|
| `SIGMAOS_LOG` | _(unset)_ | `main.rs` — tracing env-filter |
| `SIGMAOS_MIRROR_BIN` | `sigmaos-mirror` | `mirror.rs` |
| `SIGMAOS_UPDATE_SERVER` | `https://updates.sigmaos.org` | `updater.rs` |
| `SIGMA_PKG_BIN` | `sigmaos-pacman` | `updater.rs` |
| `XDG_CONFIG_HOME` | `~/.config` | `updater.rs` — config dir fallback |

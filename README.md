# SigmaOS Update System

`SigmaOS-update-system` manages rolling-release package updates for SigmaOS:
checking for new packages, downloading and verifying them, applying via
`sigmaos-pacman`, and rolling back when needed.

## Overview

- Channel model: `stable` / `beta` / `nightly`, mapped to release pockets.
- Atomic state and config writes (`.tmp` + rename, mode `0600`).
- Structured logging via `tracing`, controlled by `SIGMAOS_LOG`.
- Pre-update mirror probe via `SIGMAOS_MIRROR_BIN`.
- JSON output on `check` and `status` for scripting and GUI integration.
- Systemd timer and service in `dist/`.

## Subcommands

### `check`

Check for available updates.

```sh
sigmaos-update check
sigmaos-update check --channel nightly
sigmaos-update check --force
sigmaos-update check --json        # machine-readable output
```

### `update`

Apply all pending updates.

```sh
sigmaos-update update
sigmaos-update update --dry-run    # preview without applying
sigmaos-update update --channel beta
```

### `rollback`

Revert to a previous version.

```sh
sigmaos-update rollback            # roll back to previous version
sigmaos-update rollback --list     # list all recorded versions
sigmaos-update rollback --version 0.1.0
```

### `status`

Show current update status.

```sh
sigmaos-update status
sigmaos-update status --detailed
sigmaos-update status --json       # machine-readable output
```

### `config`

Adjust update settings.

```sh
sigmaos-update config --channel nightly
sigmaos-update config --auto-update true
sigmaos-update config --interval 3600
```

## Environment Variables

| Variable | Default | Purpose |
|----------|---------|---------|
| `SIGMAOS_LOG` | `warn` | Log level (`trace`/`debug`/`info`/`warn`/`error`) |
| `SIGMAOS_UPDATE_SERVER` | `https://updates.sigmaos.org` | Override update server base URL |
| `SIGMAOS_MIRROR_BIN` | `sigmaos-mirror` | Override mirror probe binary |
| `SIGMA_PKG_BIN` | `sigmaos-pacman` | Override package manager binary |

## Build & Test

```sh
cargo build --release
cargo test --all
cargo fmt --check
cargo clippy -- -D warnings
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) and [wiki/Development.md](wiki/Development.md).

## License

GPL-3.0-or-later

## See Also

- [SigmaOS-mirror](https://github.com/AaryanSinghChauhan09/SigmaOS-mirror) — mirror probe, consulted before downloads
- [SigmaOS-arch-system-optimizer](https://github.com/AaryanSinghChauhan09/SigmaOS-arch-system-optimizer) — applied after update
- [SigmaOS-first-boot](https://github.com/AaryanSinghChauhan09/SigmaOS-first-boot) — calls update check on first run
- [SigmaOS-build-system](https://github.com/AaryanSinghChauhan09/SigmaOS-build-system) — produces packages consumed here

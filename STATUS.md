# Status: SigmaOS Update System

**Domain:** Rolling-release package update management for SigmaOS.

**Current Version:** 0.2.0  
**Maturity:** Implemented  
**Tests:** 41 passing (unit + integration + property)

## What Works

- `check`, `update`, `rollback`, `status`, `config` CLI subcommands
- Channel model (`stable`/`beta`/`nightly`) → pocket mapping
- Atomic state/config writes (mode `0600`)
- Structured logging via `tracing`, level controlled by `SIGMAOS_LOG`
- JSON output via `--json` flag on `check` and `status`
- Pre-update mirror probe via `SIGMAOS_MIRROR_BIN`
- Systemd timer and service in `dist/`
- Full test suite: unit, integration (mockito), property (proptest)

## Known Gaps

- GPG / minisign cryptographic package verification not yet implemented
- Delta updates not supported
- No btrfs snapshot before applying updates
- `sigmaos-mirror apply` integration not wired
- Existing GitHub release tags (if any) conflict with rolling-release model and should be removed

## See Also

- [Architecture](wiki/Architecture.md)
- [Development](wiki/Development.md)
- [COMPONENT.toml](COMPONENT.toml)

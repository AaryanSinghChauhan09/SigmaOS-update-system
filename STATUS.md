# Status — SigmaOS Update System

**Domain:** rolling-release update management

## Current State

| Item | Status |
|---|---|
| Binary name | `sigmaos-update` |
| Package / crate | `sigmaos-update` (binary `sigmaos-update`, library `sigmaos_update_system`) |
| Version | `0.2.0` |
| Build | `cargo build --release` → `target/release/sigmaos-update` |
| Tests | 42 passing (31 unit, 7 integration, 4 property-based) |
| Clippy | Clean (`-D warnings`) |

## Subcommands

- `check` — query update server; `--json` output supported
- `update` — fetch, verify, install; probes mirrors first
- `rollback` — revert to a previous or specific version
- `status` — show current version, channel, last check; `--json` output supported
- `config` — set channel, auto-update, check interval

## Known Gaps

- No cryptographic package verification (GPG/ed25519)
- No delta updates
- No btrfs snapshot integration for rollback
- Update server (`updates.sigmaos.org`) does not exist yet
- `sigmaos-mirror apply` integration not implemented

## Debian-Edition Readiness

- [ ] Debian track updates via `apt`/`unattended-upgrades` (already in the
      live image); map snapshot/rollback story to dpkg journal + LVM/btrfs
      snapshots rather than pacman hooks.
- [ ] Respect `apt-listchanges`/`needrestart` conventions shipped in the
      `sigmaos-base` metapackage.

<!-- sigmaos-whats-next:begin -->

## What's next

- **Declared maturity:** `implemented`
- **Next milestone:** GPG package verification, delta updates
- **Test evidence:** 42 tests: 31 unit (atomic, mirror, updater, channels), 7 integration (mock server, atomic state, corrupt recovery, JSON helpers, CLI check/status --json), 4 property-based (sort order, JSON round-trip, TOML round-trip, pocket stability)
- Declared next milestone: GPG package verification, delta updates
- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

<!-- sigmaos-whats-next:end -->

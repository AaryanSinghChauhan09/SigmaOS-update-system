# AI-Agent Status: SigmaOS Update System

**Domain:** Rolling-release package update management for SigmaOS.  
This component is NOT an init system or configuration system; do not apply
patterns from those domains here.

## Principles in Effect

- `#![forbid(unsafe_code)]` at crate root
- Atomic writes (`.tmp` + rename) for all state files, mode `0600`
- Env-var overrides for every external binary call
- AAA test pattern + FIRST properties; `proptest` for property tests
- `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` must pass before commit
- No plaintext credentials anywhere
- SigmaOS identity only in user-facing output

## Current State (v0.2.0)

| Feature | Status |
|---------|--------|
| Atomic state/config writes | ✅ Implemented |
| `tracing` structured logging | ✅ Implemented |
| `--json` output for `check`/`status` | ✅ Implemented |
| Mirror probe (`SIGMAOS_MIRROR_BIN`) | ✅ Implemented |
| Systemd timer + service | ✅ In `dist/` |
| Integration tests (mockito) | ✅ 5 tests |
| Property tests (proptest) | ✅ 4 properties |
| CI pipeline | ✅ `.github/workflows/ci.yml` |
| Wiki | ✅ 7 pages in `wiki/` |
| COMPONENT.toml governance | ✅ Updated |

## Known Gaps (require product decision before closing)

1. **GPG/minisign verification** — `verify_package` checks non-empty signature string only; no cryptographic check.
2. **Delta updates** — full package archive downloaded every time.
3. **GUI notifier** — only best-effort `notify-send`; no dedicated notifier daemon.
4. **Btrfs snapshot before update** — no filesystem snapshot taken pre-apply.
5. **`sigmaos-mirror apply` integration** — probe runs but apply is not called.
6. **GitHub release tags** — if any exist, they conflict with rolling-release model and should be deleted via GitHub UI.

## Safe Changes for Agents

- Add new CLI flags with `--json` output from the start
- Add new `#[serde(default)]` fields to `UpdateState` or `UpdateConfig`
- Add unit tests for new logic
- Update wiki pages for new behaviour
- Update `COMPONENT.toml` `test_evidence` count after adding tests

## Unsafe Changes (require human review)

- Changing `save_state` or `save_config` write path
- Adding network calls outside the `fetch_updates` path
- Modifying the `UpdateError` variant set
- Changing file permission modes

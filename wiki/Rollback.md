# Rollback

## Rollback Procedure

```sh
# Roll back to the immediately previous version
sigmaos-update rollback

# List all recorded versions
sigmaos-update rollback --list

# Roll back to a specific version
sigmaos-update rollback --version 0.1.0
```

Rollback updates the `current_version` field in the state file and
notifies the desktop. It does not restore package or filesystem state
(full package-level rollback via btrfs snapshots is a future feature).

## State File Schema

Stored at `$XDG_STATE_HOME/sigmaos/update-state.json` with mode `0600`.

```json
{
  "last_check": 1765432100,
  "versions": ["0.1.0", "0.2.0"],
  "current_version": "0.2.0",
  "pending": [
    {
      "current_version": "0.2.0",
      "new_version": "0.3.0",
      "channel": "stable",
      "package_url": "https://updates.sigmaos.org/stable/sigmaos-0.3.0.pkg.tar.zst",
      "signature": "ed25519:...",
      "release_notes": "...",
      "published_at": "2026-12-12"
    }
  ]
}
```

All new fields use `#[serde(default)]` for forward compatibility. If the
state file is missing, `UpdateState::default()` is used. If it exists
but cannot be parsed, a `warn!` is logged and `UpdateState::default()` is
returned; the corrupt file is not overwritten until the next successful write.

## Version History Mechanics

Each successful `update` adds the new version to `versions[]`. The
`rollback --list` command displays this slice. `rollback_to_previous`
uses `versions[len-2]`; it fails with `NoPreviousVersion` if only one
version is recorded.

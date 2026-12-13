# Rollback

## Procedure

```sh
# Roll back to the immediately previous version
sigmaos-update rollback

# Roll back to a specific version
sigmaos-update rollback --version 0.1.0

# List versions known to the state file
sigmaos-update rollback --list
```

Rollback updates `current_version` in the state file and notifies the user.
It does **not** restore package or filesystem state — btrfs snapshot integration
is a known gap (see [Development](Development.md)).

## State File Schema

The state file lives at `~/.config/sigmaos/update-state.json` (or under
`XDG_CONFIG_HOME`). It is written atomically with mode `0600`.

```json
{
  "last_check": 1700000000,
  "versions": ["0.1.0", "0.2.0"],
  "current_version": "0.2.0",
  "pending": []
}
```

| Field | Type | Description |
|---|---|---|
| `last_check` | `i64 \| null` | Unix timestamp of the last `check_updates` call |
| `versions` | `string[]` | All versions seen; used by `rollback --list` |
| `current_version` | `string` | The active version string |
| `pending` | `Update[]` | Updates returned by the most recent check |

If the file is missing or corrupt, `load_state` returns `UpdateState::default()`
and logs a `warn!` message. The corrupt file is not overwritten.

## Version History Mechanics

Each successful `apply_update` call appends the new version to `versions` and
updates `current_version`. `rollback` looks up the target version in `versions`;
if not found, it returns `UpdateError::InvalidVersion`.

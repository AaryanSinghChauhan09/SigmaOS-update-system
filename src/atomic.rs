use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Write `content` to `path` atomically: write to `<path>.tmp`, set
/// permissions to `mode`, then rename into place.  The `.tmp` file is
/// removed on rename failure before the error is returned.
pub fn write_atomic(path: &Path, content: &[u8], mode: u32) -> Result<(), std::io::Error> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, content)?;
    fs::set_permissions(&tmp, fs::Permissions::from_mode(mode))?;
    if let Err(e) = fs::rename(&tmp, path) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn no_tmp_sibling_after_success() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("state.json");
        write_atomic(&dest, b"{}", 0o600).unwrap();

        let tmp = dest.with_extension("tmp");
        assert!(!tmp.exists(), ".tmp file must not exist after success");
        assert!(dest.exists(), "destination file must exist");
    }

    #[test]
    fn mode_is_set_correctly() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("config.toml");
        write_atomic(&dest, b"[x]", 0o644).unwrap();

        let perms = fs::metadata(&dest).unwrap().permissions();
        // mask to lower 9 bits
        assert_eq!(perms.mode() & 0o777, 0o644);
    }

    #[test]
    fn restricted_mode_is_set_correctly() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("secret.json");
        write_atomic(&dest, b"{}", 0o600).unwrap();

        let perms = fs::metadata(&dest).unwrap().permissions();
        assert_eq!(perms.mode() & 0o777, 0o600);
    }
}

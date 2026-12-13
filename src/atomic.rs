use std::fs;
use std::io;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

/// Write `content` to `path` atomically: write to `<path>.tmp`, set
/// permissions to `mode` (Unix), then rename into place.
///
/// If the rename fails the `.tmp` file is removed before the error is
/// returned, leaving no stale sibling.
pub fn write_atomic(path: &Path, content: &[u8], mode: u32) -> io::Result<()> {
    let tmp = path.with_extension({
        let ext = path.extension().map(|e| {
            let mut s = e.to_string_lossy().into_owned();
            s.push_str(".tmp");
            s
        });
        ext.unwrap_or_else(|| "tmp".to_string())
    });

    // Write to .tmp
    fs::write(&tmp, content)?;

    // Set permissions
    let perms = fs::Permissions::from_mode(mode);
    if let Err(e) = fs::set_permissions(&tmp, perms) {
        let _ = fs::remove_file(&tmp);
        return Err(e);
    }

    // Rename into place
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
    fn write_atomic_no_tmp_sibling_after_success() {
        // Arrange
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("state.json");
        // Act
        write_atomic(&target, b"hello", 0o600).unwrap();
        // Assert: target exists, no .tmp sibling
        assert!(target.exists());
        let tmp = target.with_extension("json.tmp");
        assert!(!tmp.exists(), "stale .tmp sibling should not exist");
    }

    #[test]
    fn write_atomic_sets_mode_0600() {
        // Arrange
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("state.json");
        // Act
        write_atomic(&target, b"data", 0o600).unwrap();
        // Assert
        let mode = fs::metadata(&target).unwrap().permissions().mode();
        // mask to low 9 permission bits
        assert_eq!(
            mode & 0o777,
            0o600,
            "expected mode 0600, got {:o}",
            mode & 0o777
        );
    }

    #[test]
    fn write_atomic_overwrites_existing_file() {
        // Arrange
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("config.toml");
        write_atomic(&target, b"v1", 0o644).unwrap();
        // Act
        write_atomic(&target, b"v2", 0o644).unwrap();
        // Assert
        let content = fs::read_to_string(&target).unwrap();
        assert_eq!(content, "v2");
    }
}

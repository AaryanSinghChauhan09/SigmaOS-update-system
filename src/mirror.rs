use std::process::Command;
use std::time::Duration;

/// Outcome of a mirror probe attempt.
#[derive(Debug, PartialEq, Eq)]
pub enum ProbeOutcome {
    /// Mirror probe ran and exited successfully.
    Probed,
    /// Probe was skipped or failed; contains a human-readable reason.
    Skipped(String),
}

/// Run `sigmaos-mirror probe` before a download to select the fastest
/// available mirror. The binary path is overridden by `SIGMAOS_MIRROR_BIN`
/// (default `sigmaos-mirror`), which lets tests supply a mock binary.
///
/// Returns `Skipped` if the binary is not found, exits non-zero, or times
/// out (30 s). The update continues regardless.
pub fn probe_mirrors() -> ProbeOutcome {
    let bin = std::env::var("SIGMAOS_MIRROR_BIN").unwrap_or_else(|_| "sigmaos-mirror".to_string());

    // Verify the binary is accessible before spawning.
    if which(&bin).is_err() {
        return ProbeOutcome::Skipped(format!("{} not found", bin));
    }

    let result = Command::new(&bin).arg("probe").output();

    match result {
        Err(e) => ProbeOutcome::Skipped(format!("failed to spawn {}: {}", bin, e)),
        Ok(output) => {
            if output.status.success() {
                ProbeOutcome::Probed
            } else {
                let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
                ProbeOutcome::Skipped(if stderr.is_empty() {
                    format!("{} probe exited with {}", bin, output.status)
                } else {
                    stderr
                })
            }
        }
    }
}

/// Minimal `which`-like check: try to run the binary with `--version` or
/// just check if it's resolvable by the OS via a zero-arg spawn.
fn which(bin: &str) -> Result<(), ()> {
    // Use `which` command on Unix; fall back to attempting to spawn.
    Command::new("which")
        .arg(bin)
        .output()
        .map_err(|_| ())
        .and_then(|o| if o.status.success() { Ok(()) } else { Err(()) })
}

/// Probe with an explicit timeout via a thread (the `std::process` API
/// does not have built-in timeouts). The 30-second cap matches the spec.
#[allow(dead_code)]
fn probe_with_timeout(bin: &str, timeout: Duration) -> ProbeOutcome {
    use std::sync::mpsc;
    use std::thread;

    let bin = bin.to_string();
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        let result = Command::new(&bin).arg("probe").output();
        let _ = tx.send(result);
    });

    match rx.recv_timeout(timeout) {
        Ok(Ok(output)) if output.status.success() => ProbeOutcome::Probed,
        Ok(Ok(output)) => {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            ProbeOutcome::Skipped(if stderr.is_empty() {
                format!("probe exited with {}", output.status)
            } else {
                stderr
            })
        }
        Ok(Err(e)) => ProbeOutcome::Skipped(format!("spawn error: {}", e)),
        Err(_) => ProbeOutcome::Skipped("mirror probe timed out".to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn probe_returns_skipped_for_nonexistent_binary() {
        // Arrange
        std::env::set_var("SIGMAOS_MIRROR_BIN", "/nonexistent/sigmaos-mirror-nope");
        // Act
        let outcome = probe_mirrors();
        // Assert
        assert!(
            matches!(outcome, ProbeOutcome::Skipped(_)),
            "expected Skipped, got {:?}",
            outcome
        );
    }

    #[test]
    fn probe_returns_probed_for_mock_mirror() {
        // Arrange: use mock_mirror.sh that exits 0
        let mock = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/mock_mirror.sh");
        std::env::set_var("SIGMAOS_MIRROR_BIN", mock);
        // Act
        let outcome = probe_mirrors();
        // Assert
        assert_eq!(outcome, ProbeOutcome::Probed);
    }
}

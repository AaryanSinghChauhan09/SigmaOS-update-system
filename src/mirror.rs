use std::io::Read;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Outcome of a mirror probe attempt.
pub enum ProbeOutcome {
    /// `sigmaos-mirror probe` exited 0 within the timeout.
    Probed,
    /// The probe was not attempted or failed; reason is included.
    Skipped(String),
}

/// Probe the update mirrors before fetching packages.
///
/// The binary to invoke is taken from `SIGMAOS_MIRROR_BIN` (default:
/// `sigmaos-mirror`).  If the binary cannot be found on PATH the probe
/// is skipped.  On non-zero exit or timeout the probe is also skipped.
pub fn probe_mirrors() -> ProbeOutcome {
    let bin = std::env::var("SIGMAOS_MIRROR_BIN").unwrap_or_else(|_| "sigmaos-mirror".to_string());

    if !binary_is_accessible(&bin) {
        return ProbeOutcome::Skipped(format!("{} not found", bin));
    }

    match run_with_timeout(&bin, &["probe"], Duration::from_secs(30)) {
        Ok(()) => ProbeOutcome::Probed,
        Err(reason) => ProbeOutcome::Skipped(reason),
    }
}

/// Return `true` when `name` can be located (absolute path exists, or
/// found in a PATH directory).
fn binary_is_accessible(name: &str) -> bool {
    let p = std::path::Path::new(name);
    // Absolute or relative-with-directory: check existence directly.
    if p.is_absolute() || p.components().count() > 1 {
        return p.exists();
    }
    // Plain name: search PATH.
    std::env::var_os("PATH")
        .unwrap_or_default()
        .to_string_lossy()
        .split(':')
        .any(|dir| std::path::Path::new(dir).join(name).exists())
}

fn run_with_timeout(bin: &str, args: &[&str], timeout: Duration) -> Result<(), String> {
    let mut child = Command::new(bin)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("spawn failed: {}", e))?;

    let status: Arc<Mutex<Option<Result<(), String>>>> = Arc::new(Mutex::new(None));
    let status_clone = Arc::clone(&status);
    let stderr_pipe = child.stderr.take();

    std::thread::spawn(move || {
        let result = child.wait().map_err(|e| e.to_string()).and_then(|s| {
            if s.success() {
                Ok(())
            } else {
                let stderr_text = stderr_pipe
                    .map(|mut r| {
                        let mut buf = String::new();
                        r.read_to_string(&mut buf).ok();
                        buf
                    })
                    .unwrap_or_default();
                Err(format!("exit {:?}: {}", s.code(), stderr_text.trim()))
            }
        });
        *status_clone.lock().unwrap() = Some(result);
    });

    let deadline = std::time::Instant::now() + timeout;
    loop {
        {
            let guard = status.lock().unwrap();
            if let Some(ref r) = *guard {
                return r.clone();
            }
        }
        if std::time::Instant::now() >= deadline {
            return Err("timeout".to_string());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Mutex, OnceLock};

    /// `SIGMAOS_MIRROR_BIN` is process-global; tests that touch it must
    /// not run concurrently, or they race and flake.
    fn env_lock() -> &'static Mutex<()> {
        static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
        LOCK.get_or_init(|| Mutex::new(()))
    }

    #[test]
    fn probe_mirrors_skipped_when_binary_missing() {
        let _guard = env_lock().lock().unwrap();
        std::env::set_var("SIGMAOS_MIRROR_BIN", "/nonexistent/sigmaos-mirror-xyzzy");
        let outcome = probe_mirrors();
        std::env::remove_var("SIGMAOS_MIRROR_BIN");
        drop(_guard);
        assert!(matches!(outcome, ProbeOutcome::Skipped(_)));
    }

    #[test]
    fn probe_mirrors_probed_with_mock_exit_zero() {
        let mock = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/mock_mirror.sh");
        assert!(
            std::path::Path::new(mock).exists(),
            "tests/mock_mirror.sh must exist for the mock probe test"
        );
        let _guard = env_lock().lock().unwrap();
        std::env::set_var("SIGMAOS_MIRROR_BIN", mock);
        let outcome = probe_mirrors();
        std::env::remove_var("SIGMAOS_MIRROR_BIN");
        drop(_guard);
        assert!(matches!(outcome, ProbeOutcome::Probed));
    }
}

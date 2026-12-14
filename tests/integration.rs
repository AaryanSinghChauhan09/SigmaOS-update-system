use sigmaos_update_system::updater::{Update, UpdateManager, UpdateState, UpdateStatus};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::sync::{Mutex, OnceLock};

/// `SIGMAOS_UPDATE_SERVER` is process-global; the in-process pipeline test
/// mutates it, so its set/remove windows are serialized behind this lock.
/// The CLI tests never touch the parent environment — they clear and
/// rebuild the child's environment explicitly — so they need no lock.
fn env_lock() -> &'static Mutex<()> {
    static LOCK: OnceLock<Mutex<()>> = OnceLock::new();
    LOCK.get_or_init(|| Mutex::new(()))
}

fn make_update(current: &str, next: &str) -> Update {
    Update {
        current_version: current.to_string(),
        new_version: next.to_string(),
        channel: "stable".to_string(),
        package_url: "https://example.com/pkg.tar.zst".to_string(),
        signature: "sig".to_string(),
        release_notes: "notes".to_string(),
        published_at: "2026-01-01".to_string(),
    }
}

// ── Task 8.2: check pipeline with mock server ────────────────────────────────
#[tokio::test]
async fn check_pipeline_returns_updates_from_mock_server() {
    let updates = vec![make_update("0.1.0", "0.2.0")];
    let body = serde_json::to_string(&updates).unwrap();

    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/stable/0.1.0")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(&body)
        .create_async()
        .await;

    let dir = tempfile::tempdir().unwrap();
    let mgr = UpdateManager::with_paths(
        dir.path().join("update.toml"),
        dir.path().join("state.json"),
    )
    .unwrap();

    // Seed state with known current version so fetch_updates uses it
    mgr.save_state(&UpdateState {
        last_check: None,
        versions: vec!["0.1.0".into()],
        current_version: "0.1.0".into(),
        pending: vec![],
    })
    .unwrap();

    {
        let _guard = env_lock().lock().unwrap();
        std::env::set_var("SIGMAOS_UPDATE_SERVER", server.url());
    }
    let result = mgr.check_updates("stable", true).await.unwrap();
    {
        let _guard = env_lock().lock().unwrap();
        std::env::remove_var("SIGMAOS_UPDATE_SERVER");
    }

    assert_eq!(result.len(), 1);
    assert_eq!(result[0].new_version, "0.2.0");
}

// ── Task 8.3: atomic state test ──────────────────────────────────────────────
#[test]
fn save_state_atomic_mode_no_tmp_sibling() {
    let dir = tempfile::tempdir().unwrap();
    let mgr = UpdateManager::with_paths(
        dir.path().join("update.toml"),
        dir.path().join("state.json"),
    )
    .unwrap();

    mgr.save_state(&UpdateState::default()).unwrap();

    let state_path = dir.path().join("state.json");
    let tmp_path = dir.path().join("state.tmp");

    assert!(state_path.exists(), "state file must exist");
    assert!(!tmp_path.exists(), ".tmp sibling must not exist after save");

    let perms = fs::metadata(&state_path).unwrap().permissions();
    assert_eq!(perms.mode() & 0o777, 0o600, "state file must be mode 0600");
}

// ── Task 8.4: corrupt state recovery ─────────────────────────────────────────
#[test]
fn corrupt_state_recovery_does_not_overwrite() {
    let dir = tempfile::tempdir().unwrap();
    let state_path = dir.path().join("state.json");
    fs::write(&state_path, b"not valid json").unwrap();

    let mgr =
        UpdateManager::with_paths(dir.path().join("update.toml"), state_path.clone()).unwrap();

    let loaded = mgr.load_state().unwrap();
    assert_eq!(loaded.current_version, "0.1.0", "should return default");
    assert!(loaded.versions.is_empty());

    // Corrupt file must NOT be overwritten
    let raw = fs::read_to_string(&state_path).unwrap();
    assert_eq!(raw, "not valid json");
}

// ── Task 8.5: JSON output test ───────────────────────────────────────────────
#[test]
fn check_to_json_output_is_valid_json_with_correct_fields() {
    let updates = vec![make_update("0.1.0", "0.2.0"), make_update("0.1.0", "0.3.0")];
    let out = UpdateManager::check_to_json("stable", "0.1.0", &updates).unwrap();

    let v: serde_json::Value = serde_json::from_str(&out).expect("output must be valid JSON");
    assert!(v.get("channel").is_some());
    assert!(v.get("current_version").is_some());
    let arr = v["updates"].as_array().expect("updates must be an array");
    assert_eq!(arr.len(), 2);
}

#[test]
fn status_to_json_null_last_check_is_valid() {
    let status = UpdateStatus {
        current_version: "0.1.0".into(),
        channel: "stable".into(),
        last_check: None,
        auto_update: false,
        pending_updates: vec![],
    };
    let out = UpdateManager::status_to_json(&status).unwrap();
    let v: serde_json::Value = serde_json::from_str(&out).expect("output must be valid JSON");
    assert!(v["last_check"].is_null());
    assert_eq!(v["pending_updates"], 0);
}

// ── CLI-level --json tests ────────────────────────────────────────────────────

/// Path of the built `sigmaos-update` binary, as provided by cargo for
/// integration tests.
fn sigmaos_update_bin() -> std::path::PathBuf {
    for key in [
        "CARGO_BIN_EXE_sigmaos-update",
        "CARGO_BIN_EXE_sigmaos_update",
    ] {
        if let Ok(path) = std::env::var(key) {
            return std::path::PathBuf::from(path);
        }
    }
    panic!("cargo must set CARGO_BIN_EXE_sigmaos-update for integration tests");
}

/// Run the CLI hermetically: a clean environment where only the config dir
/// and update-server overrides are set, so nothing touches the real HOME.
async fn run_cli(args: &[&str], config_dir: &std::path::Path, server: Option<&str>) -> String {
    let mut cmd = tokio::process::Command::new(sigmaos_update_bin());
    cmd.args(args)
        .env_clear()
        .env("SIGMAOS_CONFIG_DIR", config_dir)
        .env("SIGMAOS_LOG", "warn");
    if let Some(server) = server {
        cmd.env("SIGMAOS_UPDATE_SERVER", server);
    }
    let output = cmd.output().await.expect("sigmaos-update must run");
    assert!(
        output.status.success(),
        "CLI {:?} failed: {}",
        args,
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).expect("stdout must be valid UTF-8")
}

#[tokio::test]
async fn cli_status_json_outputs_valid_json_with_required_fields() {
    let dir = tempfile::tempdir().unwrap();
    let out = run_cli(&["status", "--json"], dir.path(), None).await;

    let v: serde_json::Value =
        serde_json::from_str(out.trim_end()).expect("status --json must print valid JSON");
    assert_eq!(v["current_version"], "0.1.0");
    assert_eq!(v["channel"], "stable");
    assert!(v.get("last_check").is_some(), "last_check key required");
    assert!(v.get("auto_update").is_some(), "auto_update key required");
    assert_eq!(v["pending_updates"], 0);
    assert!(
        out.ends_with('\n'),
        "JSON output must be newline-terminated"
    );
}

#[tokio::test]
async fn cli_check_json_outputs_updates_from_mock_server() {
    let updates = vec![make_update("0.1.0", "0.2.0")];
    let body = serde_json::to_string(&updates).unwrap();

    let mut server = mockito::Server::new_async().await;
    let _mock = server
        .mock("GET", "/stable/0.1.0")
        .with_status(200)
        .with_header("content-type", "application/json")
        .with_body(&body)
        .create_async()
        .await;

    let dir = tempfile::tempdir().unwrap();
    let out = run_cli(
        &["check", "--json", "--force"],
        dir.path(),
        Some(&server.url()),
    )
    .await;

    let v: serde_json::Value =
        serde_json::from_str(out.trim_end()).expect("check --json must print valid JSON");
    assert_eq!(v["channel"], "stable");
    assert_eq!(v["current_version"], "0.1.0");
    let arr = v["updates"].as_array().expect("updates must be an array");
    assert_eq!(arr.len(), 1);
    assert_eq!(arr[0]["new_version"], "0.2.0");
    assert_eq!(arr[0]["channel"], "stable");
    assert!(
        out.ends_with('\n'),
        "JSON output must be newline-terminated"
    );
}

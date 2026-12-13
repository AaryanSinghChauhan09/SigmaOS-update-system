use sigmaos_update_system::updater::{Update, UpdateManager, UpdateState, UpdateStatus};
use std::fs;
use std::os::unix::fs::PermissionsExt;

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

    std::env::set_var("SIGMAOS_UPDATE_SERVER", server.url());
    let result = mgr.check_updates("stable", true).await.unwrap();
    std::env::remove_var("SIGMAOS_UPDATE_SERVER");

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

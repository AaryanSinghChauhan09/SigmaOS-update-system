use sigmaos_update_system::updater::{Update, UpdateManager, UpdateState, UpdateStatus};
use std::fs;
use std::os::unix::fs::PermissionsExt;

// ── 8.2: Check pipeline test ─────────────────────────────────────────────────

#[tokio::test]
async fn check_pipeline_fetches_updates_from_mock_server() {
    // Arrange
    let mut server = mockito::Server::new_async().await;
    let updates = vec![Update {
        current_version: "0.1.0".into(),
        new_version: "0.2.0".into(),
        channel: "stable".into(),
        package_url: "https://updates.sigmaos.org/pkg.tar.zst".into(),
        signature: "ed25519:abc".into(),
        release_notes: "bug fixes".into(),
        published_at: "2026-01-01".into(),
    }];
    let body = serde_json::to_string(&updates).unwrap();

    let mock = server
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

    // Set state so current_version is "0.1.0"
    mgr.save_state(&UpdateState {
        last_check: None,
        versions: vec!["0.1.0".into()],
        current_version: "0.1.0".into(),
        pending: vec![],
    })
    .unwrap();

    // Act
    std::env::set_var("SIGMAOS_UPDATE_SERVER", server.url());
    let result = mgr.check_updates("stable", true).await;
    std::env::remove_var("SIGMAOS_UPDATE_SERVER");

    // Assert
    mock.assert_async().await;
    let fetched = result.unwrap();
    assert_eq!(fetched.len(), 1);
    assert_eq!(fetched[0].new_version, "0.2.0");
    assert_eq!(fetched[0].channel, "stable");
}

// ── 8.3: Atomic state test ───────────────────────────────────────────────────

#[test]
fn atomic_state_write_mode_0600_no_tmp_sibling() {
    // Arrange
    let dir = tempfile::tempdir().unwrap();
    let state_path = dir.path().join("state.json");
    let mgr =
        UpdateManager::with_paths(dir.path().join("update.toml"), state_path.clone()).unwrap();

    // Act
    mgr.save_state(&UpdateState::default()).unwrap();

    // Assert: file exists
    assert!(state_path.exists(), "state file should exist");

    // Assert: mode is 0600
    let mode = fs::metadata(&state_path).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600, "expected 0600, got {:o}", mode & 0o777);

    // Assert: no .tmp sibling
    let tmp = dir.path().join("state.json.tmp");
    assert!(!tmp.exists(), "stale .tmp sibling should not exist");
}

// ── 8.4: Corrupt state recovery test ────────────────────────────────────────

#[test]
fn corrupt_state_recovery_returns_default_without_overwriting() {
    // Arrange
    let dir = tempfile::tempdir().unwrap();
    let state_path = dir.path().join("state.json");
    fs::write(&state_path, b"not valid json").unwrap();
    let mgr =
        UpdateManager::with_paths(dir.path().join("update.toml"), state_path.clone()).unwrap();

    // Act
    let state = mgr.load_state().unwrap();

    // Assert: returns default
    assert_eq!(state, UpdateState::default());

    // Assert: corrupt file is not overwritten
    let raw = fs::read_to_string(&state_path).unwrap();
    assert_eq!(raw, "not valid json");
}

// ── 8.5: JSON output test ────────────────────────────────────────────────────

#[test]
fn json_output_check_to_json_parses_correctly() {
    // Arrange
    let dir = tempfile::tempdir().unwrap();
    let mgr = UpdateManager::with_paths(
        dir.path().join("update.toml"),
        dir.path().join("state.json"),
    )
    .unwrap();
    let _ = mgr; // We use the static method

    let updates = vec![
        Update {
            current_version: "0.1.0".into(),
            new_version: "0.2.0".into(),
            channel: "stable".into(),
            package_url: "https://updates.sigmaos.org/pkg.tar.zst".into(),
            signature: "sig".into(),
            release_notes: "notes".into(),
            published_at: "2026-01-01".into(),
        },
        Update {
            current_version: "0.1.0".into(),
            new_version: "0.3.0".into(),
            channel: "stable".into(),
            package_url: "https://updates.sigmaos.org/pkg2.tar.zst".into(),
            signature: "sig2".into(),
            release_notes: "more notes".into(),
            published_at: "2026-02-01".into(),
        },
    ];

    // Act
    let json = UpdateManager::check_to_json("stable", "0.1.0", &updates).unwrap();

    // Assert: valid JSON
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(v["channel"], "stable");
    assert_eq!(v["current_version"], "0.1.0");
    let arr = v["updates"].as_array().unwrap();
    assert_eq!(arr.len(), 2, "expected 2 updates in JSON output");
    assert!(v["updates"][0]["new_version"].is_string());
    assert!(v["updates"][0]["release_notes"].is_string());
}

#[test]
fn json_output_status_to_json_required_fields() {
    // Arrange
    let status = UpdateStatus {
        current_version: "0.2.0".into(),
        channel: "stable".into(),
        last_check: Some(1_765_432_100),
        auto_update: true,
        pending_updates: vec![Update {
            current_version: "0.1.0".into(),
            new_version: "0.2.0".into(),
            channel: "stable".into(),
            package_url: String::new(),
            signature: "sig".into(),
            release_notes: String::new(),
            published_at: String::new(),
        }],
    };

    // Act
    let json = UpdateManager::status_to_json(&status).unwrap();

    // Assert: valid JSON with required fields
    let v: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(v["current_version"], "0.2.0");
    assert_eq!(v["channel"], "stable");
    assert!(
        v["last_check"].is_string(),
        "last_check should be an ISO string"
    );
    assert_eq!(v["auto_update"], true);
    assert_eq!(v["pending_updates"], 1);
}

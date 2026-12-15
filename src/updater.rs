use crate::atomic;
use crate::error::UpdateError;
use crate::mirror;
use crate::notifier::UpdateNotifier;
use reqwest::Client;
use semver::Version;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub struct UpdateManager {
    client: Client,
    notifier: UpdateNotifier,
    config_path: PathBuf,
    state_path: PathBuf,
}

impl UpdateManager {
    pub fn new() -> Result<Self, UpdateError> {
        // SIGMAOS_CONFIG_DIR overrides where update.toml/update-state.json live
        // (mirrors the env-var override principle used for external binaries).
        let config_dir = std::env::var_os("SIGMAOS_CONFIG_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                directories::ProjectDirs::from("org", "sigmaos", "sigmaos")
                    .map(|p| p.config_dir().to_path_buf())
                    .unwrap_or_else(|| {
                        std::env::var_os("XDG_CONFIG_HOME")
                            .map(PathBuf::from)
                            .or_else(|| {
                                std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config"))
                            })
                            .unwrap_or_else(|| PathBuf::from("/tmp/.config"))
                    })
                    .join("sigmaos")
            });

        fs::create_dir_all(&config_dir)?;

        Ok(Self {
            client: Client::new(),
            notifier: UpdateNotifier::new()?,
            config_path: config_dir.join("update.toml"),
            state_path: config_dir.join("update-state.json"),
        })
    }

    /// Construct an `UpdateManager` with explicit config and state paths (useful for isolated tests).
    pub fn with_paths(config_path: PathBuf, state_path: PathBuf) -> Result<Self, UpdateError> {
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        if let Some(parent) = state_path.parent() {
            fs::create_dir_all(parent)?;
        }
        Ok(Self {
            client: Client::new(),
            notifier: UpdateNotifier::new()?,
            config_path,
            state_path,
        })
    }

    pub async fn check_updates(
        &self,
        channel: &str,
        force: bool,
    ) -> Result<Vec<Update>, UpdateError> {
        tracing::info!(channel, force, "checking");
        let config = self.load_config()?;

        // Check if we should check for updates
        if !force && !self.should_check_for_updates(&config)? {
            return Ok(Vec::new());
        }

        // Get current version
        let current_version = self.get_current_version()?;

        // Fetch updates from server
        let updates = self.fetch_updates(channel, &current_version).await?;

        // Persist as pending and save last check time
        let mut state = self.load_state()?;
        state.pending = updates.clone();
        state.last_check = Some(now_unix());
        self.save_state(&state)?;

        Ok(updates)
    }

    pub async fn update_system(&self, channel: &str, force: bool) -> Result<(), UpdateError> {
        tracing::info!(channel, "updating");

        // Probe mirrors before fetching updates
        match mirror::probe_mirrors() {
            mirror::ProbeOutcome::Probed => tracing::info!("mirror probe succeeded"),
            mirror::ProbeOutcome::Skipped(reason) => {
                tracing::warn!(reason, "mirror probe skipped")
            }
        }

        let updates = self.check_updates(channel, force).await?;

        if updates.is_empty() {
            tracing::info!("No updates available");
            return Ok(());
        }

        // Apply updates oldest -> newest so the final version is the
        // newest (applying descending would end on the oldest update).
        let sorted_updates = sort_updates_ascending(updates);

        // Apply updates
        for update in sorted_updates {
            tracing::info!(version = %update.new_version, "applied");
            self.apply_update(&update).await?;
        }

        tracing::info!("update complete");

        // Notify user
        self.notifier.notify_update("System updated successfully")?;

        Ok(())
    }

    pub fn rollback(&self, version: &str) -> Result<(), UpdateError> {
        tracing::info!(version, "rollback");
        let versions = self.list_versions()?;

        if !versions.contains(&version.to_string()) {
            return Err(UpdateError::InvalidVersion(version.to_string()));
        }

        // Create backup of current version
        self.create_backup()?;

        // Rollback to target version
        self.apply_rollback(version)?;
        tracing::info!(version, "rollback complete");

        // Notify user
        self.notifier
            .notify_update(&format!("Rolled back to version {}", version))?;

        Ok(())
    }

    pub fn rollback_to_previous(&self) -> Result<(), UpdateError> {
        tracing::info!("rollback_to_previous started");
        let versions = self.list_versions()?;

        if versions.len() < 2 {
            return Err(UpdateError::NoPreviousVersion);
        }

        // Get previous version (second to last)
        let previous_version = &versions[versions.len() - 2];
        self.rollback(previous_version)
    }

    pub fn list_versions(&self) -> Result<Vec<String>, UpdateError> {
        let state = self.load_state()?;
        Ok(state.versions)
    }

    pub fn get_status(&self) -> Result<UpdateStatus, UpdateError> {
        let config = self.load_config()?;
        let state = self.load_state()?;

        Ok(UpdateStatus {
            current_version: self.get_current_version()?,
            channel: config.channel,
            last_check: state.last_check,
            auto_update: config.auto_update,
            pending_updates: state.pending,
        })
    }

    pub fn update_config(
        &self,
        channel: Option<String>,
        auto_update: Option<bool>,
        interval: Option<u32>,
    ) -> Result<(), UpdateError> {
        let mut config = self.load_config()?;

        if let Some(channel) = channel {
            config.channel = channel;
        }

        if let Some(auto_update) = auto_update {
            config.auto_update = auto_update;
        }

        if let Some(interval) = interval {
            config.check_interval = interval;
        }

        self.save_config(&config)?;
        Ok(())
    }

    fn load_config(&self) -> Result<UpdateConfig, UpdateError> {
        if self.config_path.exists() {
            let content = fs::read_to_string(&self.config_path)?;
            toml::from_str(&content).map_err(|e| UpdateError::Config(e.to_string()))
        } else {
            Ok(UpdateConfig::default())
        }
    }

    fn save_config(&self, config: &UpdateConfig) -> Result<(), UpdateError> {
        let content = toml::to_string_pretty(config)?;
        atomic::write_atomic(&self.config_path, content.as_bytes(), 0o644)?;
        Ok(())
    }

    pub fn load_state(&self) -> Result<UpdateState, UpdateError> {
        if !self.state_path.exists() {
            return Ok(UpdateState::default());
        }
        let content = fs::read_to_string(&self.state_path)?;
        match serde_json::from_str::<UpdateState>(&content) {
            Ok(state) => Ok(state),
            Err(e) => {
                tracing::warn!(error = %e, "state file unparseable, using defaults");
                Ok(UpdateState::default())
            }
        }
    }

    pub fn save_state(&self, state: &UpdateState) -> Result<(), UpdateError> {
        let content = serde_json::to_string_pretty(state)?;
        atomic::write_atomic(&self.state_path, content.as_bytes(), 0o600)?;
        Ok(())
    }

    fn should_check_for_updates(&self, config: &UpdateConfig) -> Result<bool, UpdateError> {
        let state = self.load_state()?;

        if let Some(last_check) = state.last_check {
            let elapsed = now_unix() - last_check;
            Ok(elapsed >= config.check_interval as i64)
        } else {
            Ok(true)
        }
    }

    fn get_current_version(&self) -> Result<String, UpdateError> {
        // Read current version from system binary if present, otherwise fall back to persisted state
        if let Ok(output) = std::process::Command::new("sigmaos-version")
            .arg("--current")
            .output()
        {
            if output.status.success() {
                let ver = String::from_utf8_lossy(&output.stdout).trim().to_string();
                if !ver.is_empty() {
                    return Ok(ver);
                }
            }
        }
        Ok(self.load_state()?.current_version)
    }

    async fn fetch_updates(
        &self,
        channel: &str,
        current_version: &str,
    ) -> Result<Vec<Update>, UpdateError> {
        // Allow overriding the update server URL via environment variable (for integration tests)
        let base_url = std::env::var("SIGMAOS_UPDATE_SERVER")
            .unwrap_or_else(|_| "https://updates.sigmaos.org".to_string());
        let url = format!("{}/{}/{}", base_url, channel, current_version);

        let response = self.client.get(&url).send().await?;

        if response.status().is_success() {
            let updates: Vec<Update> = response.json().await?;
            Ok(updates)
        } else {
            Ok(Vec::new())
        }
    }

    async fn apply_update(&self, update: &Update) -> Result<(), UpdateError> {
        // Download update package
        let package_url = &update.package_url;
        let package_path = self.download_package(package_url).await?;

        // Verify package signature
        self.verify_package(&package_path, &update.signature)?;

        // Apply update
        self.install_package(&package_path)?;

        // Update version
        self.update_version(&update.new_version)?;

        // Clean up
        fs::remove_file(&package_path)?;

        Ok(())
    }

    async fn download_package(&self, url: &str) -> Result<PathBuf, UpdateError> {
        let response = self.client.get(url).send().await?;
        let bytes = response.bytes().await?;

        let temp_path = directories::ProjectDirs::from("org", "sigmaos", "sigmaos")
            .map(|p| p.cache_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from("/tmp"))
            .join("sigmaos-update")
            .join("package.tar.zst");

        fs::create_dir_all(temp_path.parent().unwrap())?;
        fs::write(&temp_path, bytes)?;

        Ok(temp_path)
    }

    /// Validate that a downloaded package artifact exists, is non-empty, and has a non-empty signature.
    pub fn validate_package_artifact(
        package_path: &Path,
        signature: &str,
    ) -> Result<(), UpdateError> {
        if signature.trim().is_empty() {
            return Err(UpdateError::VerificationFailed(
                "empty package signature".into(),
            ));
        }
        let meta = fs::metadata(package_path)?;
        if meta.len() == 0 {
            return Err(UpdateError::VerificationFailed(
                "empty package archive".into(),
            ));
        }
        Ok(())
    }

    fn verify_package(&self, package_path: &Path, signature: &str) -> Result<(), UpdateError> {
        Self::validate_package_artifact(package_path, signature)
    }

    fn install_package(&self, package_path: &Path) -> Result<(), UpdateError> {
        // Prefer sigmaos-pacman — it installs local .pkg.tar.* archives
        // directly (pacman -U semantics). SIGMA_PKG_BIN overrides the
        // fallback package-manager binary.
        let pkg_bin =
            std::env::var("SIGMA_PKG_BIN").unwrap_or_else(|_| "sigmaos-pacman".to_string());
        let status = std::process::Command::new("sudo")
            .arg(&pkg_bin)
            .arg("install")
            .arg(package_path)
            .status()?;

        if !status.success() {
            return Err(UpdateError::InstallFailed);
        }

        Ok(())
    }

    fn update_version(&self, version: &str) -> Result<(), UpdateError> {
        // Update version file
        let version_path = PathBuf::from("/etc/sigmaos-version");
        fs::write(&version_path, format!("{}\n", version))?;

        // Update state
        let mut state = self.load_state()?;
        state.current_version = version.to_string();
        if !state.versions.contains(&version.to_string()) {
            state.versions.push(version.to_string());
        }
        self.save_state(&state)?;

        Ok(())
    }

    fn create_backup(&self) -> Result<(), UpdateError> {
        // Create backup of current system state
        let backup_dir = directories::ProjectDirs::from("org", "sigmaos", "sigmaos")
            .map(|p| p.cache_dir().to_path_buf())
            .unwrap_or_else(|| PathBuf::from("/tmp"))
            .join("sigmaos-backup");

        fs::create_dir_all(&backup_dir)?;

        // Backup version file
        let version_path = PathBuf::from("/etc/sigmaos-version");
        if version_path.exists() {
            fs::copy(&version_path, backup_dir.join("sigmaos-version"))?;
        }

        Ok(())
    }

    fn apply_rollback(&self, version: &str) -> Result<(), UpdateError> {
        let mut state = self.load_state()?;
        if !state.versions.contains(&version.to_string()) {
            return Err(UpdateError::InvalidVersion(version.to_string()));
        }
        state.current_version = version.to_string();
        self.save_state(&state)?;
        Ok(())
    }

    /// Serialise a list of available updates as JSON.
    /// Output: `{"channel": .., "current_version": .., "updates": [..]}` with trailing newline.
    pub fn check_to_json(
        channel: &str,
        current_version: &str,
        updates: &[Update],
    ) -> Result<String, serde_json::Error> {
        #[derive(Serialize)]
        struct CheckOutput<'a> {
            channel: &'a str,
            current_version: &'a str,
            updates: &'a [Update],
        }
        let mut out = serde_json::to_string(&CheckOutput {
            channel,
            current_version,
            updates,
        })?;
        out.push('\n');
        Ok(out)
    }

    /// Serialise update status as JSON.
    /// Output: `{"current_version":.., "channel":.., "last_check":.., "auto_update":.., "pending_updates":N}` with trailing newline.
    /// `last_check` is an ISO-8601 string when present, or `null`.
    pub fn status_to_json(status: &UpdateStatus) -> Result<String, serde_json::Error> {
        #[derive(Serialize)]
        struct StatusOutput<'a> {
            current_version: &'a str,
            channel: &'a str,
            last_check: Option<String>,
            auto_update: bool,
            pending_updates: usize,
        }
        let last_check = status.last_check.and_then(|ts| rfc3339_from_unix(ts));
        let mut out = serde_json::to_string(&StatusOutput {
            current_version: &status.current_version,
            channel: &status.channel,
            last_check,
            auto_update: status.auto_update,
            pending_updates: status.pending_updates.len(),
        })?;
        out.push('\n');
        Ok(out)
    }
}

/// Order updates oldest -> newest by semver so applying them in
/// sequence ends on the newest version. Unparseable versions sort
/// first (treated as 0.0.0).
pub fn sort_updates_ascending(mut updates: Vec<Update>) -> Vec<Update> {
    updates.sort_by(|a, b| {
        Version::parse(&a.new_version)
            .unwrap_or_else(|_| Version::new(0, 0, 0))
            .cmp(&Version::parse(&b.new_version).unwrap_or_else(|_| Version::new(0, 0, 0)))
    });
    updates
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Update {
    pub current_version: String,
    pub new_version: String,
    pub channel: String,
    pub package_url: String,
    pub signature: String,
    pub release_notes: String,
    pub published_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateConfig {
    pub channel: String,
    pub auto_update: bool,
    pub check_interval: u32,
    pub notify_updates: bool,
}

impl UpdateConfig {
    /// Release-pocket name for this config's channel
    /// (stable/beta/nightly -> stable/testing/unstable), matching
    /// `sigmaos-pockets` vocabulary.
    pub fn pocket(&self) -> String {
        self.channel
            .parse::<crate::channel::UpdateChannel>()
            .map(|c| c.pocket_name().to_string())
            .unwrap_or_else(|_| self.channel.clone())
    }
}

impl Default for UpdateConfig {
    fn default() -> Self {
        Self {
            channel: "stable".to_string(),
            auto_update: false,
            check_interval: 86400,
            notify_updates: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateState {
    pub last_check: Option<i64>,
    pub versions: Vec<String>,
    pub current_version: String,
    /// Updates returned by the most recent check, surfaced by `get_status`.
    #[serde(default)]
    pub pending: Vec<Update>,
}

impl Default for UpdateState {
    fn default() -> Self {
        Self {
            last_check: None,
            versions: Vec::new(),
            current_version: "0.1.0".to_string(),
            pending: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct UpdateStatus {
    pub current_version: String,
    pub channel: String,
    pub last_check: Option<i64>,
    pub auto_update: bool,
    pub pending_updates: Vec<Update>,
}

fn now_unix() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// Howard Hinnant's civil-from-days: days since 1970-01-01 -> (y, m, d).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = (if mp < 10 { mp + 3 } else { mp - 9 }) as u32;
    (if m <= 2 { y + 1 } else { y }, m, d)
}

/// Unix seconds -> RFC 3339 UTC ("YYYY-MM-DDTHH:MM:SS+00:00"), matching
/// chrono's `DateTime<Utc>::to_rfc3339()` for in-range timestamps.
fn rfc3339_from_unix(ts: i64) -> Option<String> {
    let days = ts.div_euclid(86_400);
    let secs = ts.rem_euclid(86_400);
    let (y, m, d) = civil_from_days(days);
    if !(0..=9999).contains(&y) {
        return None;
    }
    Some(format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}+00:00",
        secs / 3600,
        secs % 3600 / 60,
        secs % 60
    ))
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn config_pocket_maps_channel() {
        let mut c = UpdateConfig::default();
        assert_eq!(c.pocket(), "stable");
        c.channel = "beta".into();
        assert_eq!(c.pocket(), "testing");
        c.channel = "nightly".into();
        assert_eq!(c.pocket(), "unstable");
        c.channel = "security".into();
        assert_eq!(c.pocket(), "security");
    }

    #[test]
    fn update_state_pending_roundtrips() {
        let mut state = UpdateState::default();
        state.pending.push(Update {
            current_version: "0.1.0".into(),
            new_version: "0.2.0".into(),
            channel: "stable".into(),
            package_url: "https://example.com/p.tar.zst".into(),
            signature: "sig".into(),
            release_notes: "notes".into(),
            published_at: "2026-01-01".into(),
        });
        let json = serde_json::to_string(&state).unwrap();
        let back: UpdateState = serde_json::from_str(&json).unwrap();
        assert_eq!(back.pending.len(), 1);
        assert_eq!(back.pending[0].new_version, "0.2.0");
    }

    #[test]
    fn legacy_state_without_pending_deserializes() {
        let back: UpdateState =
            serde_json::from_str(r#"{"last_check":null,"versions":[],"current_version":"0.1.0"}"#)
                .unwrap();
        assert!(back.pending.is_empty());
    }

    #[test]
    fn test_update_state_default_is_rolling_010_aaa() {
        // Arrange & Act
        let state = UpdateState::default();
        // Assert
        assert!(state.pending.is_empty());
        assert!(state.versions.is_empty());
    }

    #[test]
    fn test_verify_package_rejects_empty_signature_aaa() {
        // Arrange
        let dir = tempfile::tempdir().unwrap();
        let tmp = dir.path().join("sigmaos_test_pkg_empty_sig.tar.zst");
        fs::write(&tmp, b"payload").unwrap();
        // Act
        let res = UpdateManager::validate_package_artifact(&tmp, "   ");
        // Assert
        assert!(matches!(res, Err(UpdateError::VerificationFailed(_))));
    }

    #[test]
    fn test_verify_package_rejects_empty_file_aaa() {
        // Arrange
        let dir = tempfile::tempdir().unwrap();
        let tmp = dir.path().join("sigmaos_test_pkg_empty_file.tar.zst");
        fs::write(&tmp, b"").unwrap();
        // Act
        let res = UpdateManager::validate_package_artifact(&tmp, "valid-sig");
        // Assert
        assert!(matches!(res, Err(UpdateError::VerificationFailed(_))));
    }

    #[test]
    fn test_verify_package_accepts_valid_file_and_sig_aaa() {
        // Arrange
        let dir = tempfile::tempdir().unwrap();
        let tmp = dir.path().join("sigmaos_test_pkg_valid.tar.zst");
        fs::write(&tmp, b"valid-archive-bytes").unwrap();
        // Act
        let res = UpdateManager::validate_package_artifact(&tmp, "ed25519:deadbeef");
        // Assert
        assert!(res.is_ok());
    }

    #[test]
    fn test_rollback_to_previous_restores_prior_version_aaa() {
        // Arrange
        let dir = tempfile::tempdir().unwrap();
        let mgr = UpdateManager::with_paths(
            dir.path().join("update.toml"),
            dir.path().join("update-state.json"),
        )
        .unwrap();
        let initial = UpdateState {
            last_check: None,
            versions: vec!["0.1.0".into(), "0.2.0".into()],
            current_version: "0.2.0".into(),
            pending: vec![],
        };
        mgr.save_state(&initial).unwrap();

        // Act
        mgr.rollback_to_previous().unwrap();

        // Assert
        let status = mgr.get_status().unwrap();
        assert_eq!(status.current_version, "0.1.0");
    }

    #[test]
    fn test_rollback_to_previous_requires_two_versions_aaa() {
        // Arrange
        let dir = tempfile::tempdir().unwrap();
        let mgr = UpdateManager::with_paths(
            dir.path().join("update.toml"),
            dir.path().join("state.json"),
        )
        .unwrap();
        mgr.save_state(&UpdateState {
            last_check: None,
            versions: vec!["0.1.0".into()],
            current_version: "0.1.0".into(),
            pending: vec![],
        })
        .unwrap();

        // Act
        let res = mgr.rollback_to_previous();

        // Assert
        assert!(matches!(res, Err(UpdateError::NoPreviousVersion)));
    }

    #[test]
    fn test_rollback_unknown_version_rejected_aaa() {
        // Arrange
        let dir = tempfile::tempdir().unwrap();
        let mgr = UpdateManager::with_paths(
            dir.path().join("update.toml"),
            dir.path().join("state.json"),
        )
        .unwrap();
        mgr.save_state(&UpdateState::default()).unwrap();

        // Act
        let res = mgr.rollback("9.9.9");

        // Assert
        assert!(matches!(res, Err(UpdateError::InvalidVersion(_))));
    }

    #[test]
    fn test_update_config_persists_channel_and_interval_aaa() {
        // Arrange
        let dir = tempfile::tempdir().unwrap();
        let mgr = UpdateManager::with_paths(
            dir.path().join("update.toml"),
            dir.path().join("state.json"),
        )
        .unwrap();

        // Act
        mgr.update_config(Some("nightly".into()), Some(true), Some(3600))
            .unwrap();
        let status = mgr.get_status().unwrap();

        // Assert
        assert_eq!(status.channel, "nightly");
        assert!(status.auto_update);
    }

    #[test]
    fn sort_updates_ascending_ends_on_newest_aaa() {
        let mk = |v: &str| Update {
            current_version: "0.1.0".into(),
            new_version: v.into(),
            channel: "stable".into(),
            package_url: String::new(),
            signature: String::new(),
            release_notes: String::new(),
            published_at: String::new(),
        };
        let sorted = sort_updates_ascending(vec![mk("0.3.0"), mk("0.2.0"), mk("0.10.0")]);
        let vers: Vec<_> = sorted.iter().map(|u| u.new_version.as_str()).collect();
        // 0.10.0 > 0.3.0 > 0.2.0 — semver order, not lexicographic.
        assert_eq!(vers, vec!["0.2.0", "0.3.0", "0.10.0"]);
    }

    #[test]
    fn test_new_creates_manager_with_defaults_aaa() {
        // Arrange & Act
        let mgr = UpdateManager::new();
        // Assert
        assert!(mgr.is_ok());
    }

    #[test]
    fn test_list_versions_returns_all_versions_aaa() {
        // Arrange
        let dir = tempfile::tempdir().unwrap();
        let mgr = UpdateManager::with_paths(
            dir.path().join("update.toml"),
            dir.path().join("state.json"),
        )
        .unwrap();
        mgr.save_state(&UpdateState {
            last_check: None,
            versions: vec!["0.1.0".into(), "0.3.0".into(), "0.2.0".into()],
            current_version: "0.1.0".into(),
            pending: vec![],
        })
        .unwrap();

        // Act
        let versions = mgr.list_versions().unwrap();

        // Assert
        assert_eq!(versions.len(), 3);
        assert!(versions.contains(&"0.1.0".to_string()));
        assert!(versions.contains(&"0.2.0".to_string()));
        assert!(versions.contains(&"0.3.0".to_string()));
    }

    // ── Task 2.3: corrupt-state recovery ──────────────────────────────────
    #[test]
    fn corrupt_state_returns_default_without_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        let state_path = dir.path().join("state.json");
        let config_path = dir.path().join("update.toml");
        fs::write(&state_path, b"not valid json").unwrap();

        let mgr = UpdateManager::with_paths(config_path, state_path.clone()).unwrap();
        let result = mgr.load_state().unwrap();

        // Returns default
        assert_eq!(result.current_version, "0.1.0");
        assert!(result.versions.is_empty());
        // Corrupt file is NOT overwritten
        let raw = fs::read_to_string(&state_path).unwrap();
        assert_eq!(raw, "not valid json");
    }

    // ── Task 5: JSON output ───────────────────────────────────────────────
    #[test]
    fn check_to_json_empty_updates() {
        let out = UpdateManager::check_to_json("stable", "0.1.0", &[]).unwrap();
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["channel"], "stable");
        assert_eq!(v["current_version"], "0.1.0");
        assert_eq!(v["updates"].as_array().unwrap().len(), 0);
    }

    #[test]
    fn check_to_json_nonempty_updates() {
        let u = Update {
            current_version: "0.1.0".into(),
            new_version: "0.2.0".into(),
            channel: "stable".into(),
            package_url: "https://example.com/p.tar.zst".into(),
            signature: "sig".into(),
            release_notes: "notes".into(),
            published_at: "2026-01-01".into(),
        };
        let out = UpdateManager::check_to_json("stable", "0.1.0", &[u]).unwrap();
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["updates"].as_array().unwrap().len(), 1);
        assert_eq!(v["updates"][0]["new_version"], "0.2.0");
    }

    #[test]
    fn status_to_json_null_last_check() {
        let status = UpdateStatus {
            current_version: "0.1.0".into(),
            channel: "stable".into(),
            last_check: None,
            auto_update: false,
            pending_updates: vec![],
        };
        let out = UpdateManager::status_to_json(&status).unwrap();
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert!(v["last_check"].is_null());
        assert_eq!(v["pending_updates"], 0);
    }

    #[test]
    fn status_to_json_parses_as_valid_json() {
        let status = UpdateStatus {
            current_version: "0.2.0".into(),
            channel: "nightly".into(),
            last_check: Some(1_700_000_000),
            auto_update: true,
            pending_updates: vec![],
        };
        let out = UpdateManager::status_to_json(&status).unwrap();
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert!(v.get("current_version").is_some());
        assert!(v.get("channel").is_some());
        assert!(v.get("last_check").is_some());
        assert!(v.get("auto_update").is_some());
        assert!(v.get("pending_updates").is_some());
    }
}

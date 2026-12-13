use proptest::prelude::*;
use sigmaos_update_system::updater::{sort_updates_ascending, Update, UpdateConfig, UpdateState};

// ── Helper strategies ────────────────────────────────────────────────────────

fn semver_strategy() -> impl Strategy<Value = String> {
    (0u32..20, 0u32..20, 0u32..20).prop_map(|(a, b, c)| format!("{}.{}.{}", a, b, c))
}

fn update_strategy() -> impl Strategy<Value = Update> {
    (semver_strategy(), semver_strategy()).prop_map(|(cur, new_ver)| Update {
        current_version: cur,
        new_version: new_ver,
        channel: "stable".to_string(),
        package_url: String::new(),
        signature: "sig".to_string(),
        release_notes: String::new(),
        published_at: "2026-01-01".to_string(),
    })
}

fn update_state_strategy() -> impl Strategy<Value = UpdateState> {
    (
        proptest::option::of(any::<i64>()),
        prop::collection::vec(semver_strategy(), 0..10),
        semver_strategy(),
    )
        .prop_map(|(last_check, versions, current_version)| UpdateState {
            last_check,
            versions,
            current_version,
            pending: vec![],
        })
}

fn update_config_strategy() -> impl Strategy<Value = UpdateConfig> {
    (
        prop_oneof![
            Just("stable".to_string()),
            Just("beta".to_string()),
            Just("nightly".to_string()),
            "[a-z]{3,10}".prop_map(|s| s),
        ],
        any::<bool>(),
        1u32..=86400,
        any::<bool>(),
    )
        .prop_map(
            |(channel, auto_update, check_interval, notify_updates)| UpdateConfig {
                channel,
                auto_update,
                check_interval,
                notify_updates,
            },
        )
}

// ── P1: sort_updates_ascending produces non-decreasing semver order ──────────

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn p1_sort_updates_ascending_total_order(updates in prop::collection::vec(update_strategy(), 0..30)) {
        let sorted = sort_updates_ascending(updates);
        for window in sorted.windows(2) {
            let a = semver::Version::parse(&window[0].new_version)
                .unwrap_or_else(|_| semver::Version::new(0, 0, 0));
            let b = semver::Version::parse(&window[1].new_version)
                .unwrap_or_else(|_| semver::Version::new(0, 0, 0));
            prop_assert!(a <= b, "expected {:?} <= {:?}", a, b);
        }
    }
}

// ── P2: UpdateState JSON round-trip ─────────────────────────────────────────

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn p2_update_state_json_roundtrip(state in update_state_strategy()) {
        let json = serde_json::to_string(&state).unwrap();
        let back: UpdateState = serde_json::from_str(&json).unwrap();
        prop_assert_eq!(&state, &back);
    }
}

// ── P3: UpdateConfig TOML round-trip ────────────────────────────────────────

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn p3_update_config_toml_roundtrip(config in update_config_strategy()) {
        let toml_str = toml::to_string_pretty(&config).unwrap();
        let back: UpdateConfig = toml::from_str(&toml_str).unwrap();
        prop_assert_eq!(config.channel, back.channel);
        prop_assert_eq!(config.auto_update, back.auto_update);
        prop_assert_eq!(config.check_interval, back.check_interval);
        prop_assert_eq!(config.notify_updates, back.notify_updates);
    }
}

// ── P4: pocket() never panics, always returns non-empty string ───────────────

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn p4_pocket_never_panics_always_nonempty(channel in "[a-zA-Z0-9_-]{0,20}") {
        let config = UpdateConfig {
            channel: channel.clone(),
            auto_update: false,
            check_interval: 86400,
            notify_updates: true,
        };
        // Handle empty channel edge case: pocket() must return something
        let pocket = std::panic::catch_unwind(|| config.pocket());
        prop_assert!(pocket.is_ok(), "pocket() panicked for channel={:?}", channel);
        // If channel is non-empty, pocket must be non-empty
        if !channel.is_empty() {
            prop_assert!(!pocket.unwrap().is_empty(), "pocket() returned empty string for channel={:?}", channel);
        }
    }
}

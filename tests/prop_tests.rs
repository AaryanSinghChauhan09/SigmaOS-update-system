use proptest::prelude::*;
use sigmaos_update_system::updater::{sort_updates_ascending, Update, UpdateConfig, UpdateState};

fn arb_semver() -> impl Strategy<Value = String> {
    // Generate valid semver-like strings: major.minor.patch
    (0u32..=10, 0u32..=20, 0u32..=50).prop_map(|(ma, mi, pa)| format!("{}.{}.{}", ma, mi, pa))
}

fn arb_update(version: String) -> Update {
    Update {
        current_version: "0.1.0".to_string(),
        new_version: version,
        channel: "stable".to_string(),
        package_url: String::new(),
        signature: String::new(),
        release_notes: String::new(),
        published_at: String::new(),
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    // P1: sort_updates_ascending produces a total non-decreasing semver order
    #[test]
    fn p1_sort_updates_ascending_total_order(versions in prop::collection::vec(arb_semver(), 0..20)) {
        let updates: Vec<Update> = versions.iter().map(|v| arb_update(v.clone())).collect();
        let sorted = sort_updates_ascending(updates);
        for w in sorted.windows(2) {
            let a = semver::Version::parse(&w[0].new_version).unwrap_or_else(|_| semver::Version::new(0,0,0));
            let b = semver::Version::parse(&w[1].new_version).unwrap_or_else(|_| semver::Version::new(0,0,0));
            prop_assert!(a <= b, "not non-decreasing: {} > {}", a, b);
        }
    }

    // P2: UpdateState JSON round-trip
    #[test]
    fn p2_update_state_json_roundtrip(
        last_check in prop::option::of(any::<i64>()),
        current_version in arb_semver(),
        versions in prop::collection::vec(arb_semver(), 0..5),
    ) {
        let state = UpdateState {
            last_check,
            versions: versions.clone(),
            current_version: current_version.clone(),
            pending: vec![],
        };
        let json = serde_json::to_string(&state).unwrap();
        let back: UpdateState = serde_json::from_str(&json).unwrap();
        prop_assert_eq!(back.last_check, state.last_check);
        prop_assert_eq!(back.current_version, state.current_version);
        prop_assert_eq!(back.versions, state.versions);
        prop_assert!(back.pending.is_empty());
    }

    // P3: UpdateConfig TOML round-trip
    #[test]
    fn p3_update_config_toml_roundtrip(
        channel in prop::sample::select(vec!["stable", "beta", "nightly", "security"]),
        auto_update in any::<bool>(),
        check_interval in 60u32..=86400,
        notify_updates in any::<bool>(),
    ) {
        let config = UpdateConfig {
            channel: channel.to_string(),
            auto_update,
            check_interval,
            notify_updates,
        };
        let toml_str = toml::to_string_pretty(&config).unwrap();
        let back: UpdateConfig = toml::from_str(&toml_str).unwrap();
        prop_assert_eq!(back.channel, config.channel);
        prop_assert_eq!(back.auto_update, config.auto_update);
        prop_assert_eq!(back.check_interval, config.check_interval);
        prop_assert_eq!(back.notify_updates, config.notify_updates);
    }

    // P4: pocket() never panics and always returns a non-empty string
    #[test]
    fn p4_pocket_never_panics(channel in "\\w{1,20}") {
        let config = UpdateConfig {
            channel: channel.clone(),
            auto_update: false,
            check_interval: 86400,
            notify_updates: true,
        };
        let pocket = config.pocket();
        prop_assert!(!pocket.is_empty(), "pocket must be non-empty for channel '{}'", channel);
    }
}

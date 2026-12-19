---
name: sigmaos-update-system-maintenance
description: "Maintain SigmaOS-update-system (sigmaos): SigmaOS rolling release update system — channel/pocket-based update manager"
---

# SigmaOS-update-system Maintenance & Parity Skill

Use this skill whenever modifying `SigmaOS-update-system` code, manifests, tests, or documentation.

## 1. Current Component Status (Observed)

- **Component:** `SigmaOS-update-system` · **Version:** `0.2.0` · **Category:** `sigmaos` · **Maturity:** `implemented`
- **Primary Language:** `Rust` · **Source Files:** 9 (1437 non-empty LOC) · **Dedicated Test Files:** 3
- **Rust Safety Guard (`#![forbid(unsafe_code)]`):** Yes
- **Provides:** `update_manager`, `release_channel`, `json_status`, `atomic_state`
- **Depends On:** `sigmaos-config-system`, `sigmaos-build-system`
- **Test Evidence:** 42 tests: 31 unit (atomic, mirror, updater, channels), 7 integration (mock server, atomic state, corrupt recovery, JSON helpers, CLI check/status --json), 4 property-based (sort order, JSON round-trip, TOML round-trip, pocket stability)
- **Next Milestone:** GPG package verification, delta updates

## 2. Source of Truth

- `COMPONENT.toml`: component contract (`provides`, `depends_on`), version, and maturity.
- `STATUS.md` & `wiki/`: current working status, connections, and dated roadmap.
- `tools-sigmaos.sh`: fleet interconnect hook.
- Key source files: `src/atomic.rs`, `src/channel.rs`, `src/error.rs`, `src/lib.rs`, `src/main.rs`, `src/mirror.rs`, `src/notifier.rs`, `src/support.rs`, `src/updater.rs`

## 3. Domain Rules & Open-Source OS Parity (CLI Utilities, Coreutils, Developer Tools & Libraries)

- **Competitor Parity Benchmarks (Internal Reference Only):** GNU/BSD coreutils, ripgrep/fd (zero-alloc streaming), git/Jujutsu, cargo-nextest, POSIX/SUSv4.
- **SigmaOS Core Mandates:**
  - **No Demo & No Stub:** ship real, tested code; never leave `todo!()` or dummy outputs.
  - **SigmaOS Identity Only:** never leak upstream/external project names into shipped code, comments, or UI. Maintain `GPL-3.0-or-later`.
  - **SOLID, GRASP & Systems Discipline:** Single Responsibility, Interface Segregation, Separation of Mechanism & Policy, Fail-Fast, Secure Defaults, DRY/KISS/YAGNI.
  - **Git & Security Hygiene:** single `main` branch (feature branches only for isolated tests, merged after passing), zero hardcoded secrets, no stale tags/releases.
- **Domain-Specific Rules:**
  - Provide fast startup, deterministic exit codes, clean stdin/stdout/stderr separation, and `--json` output where applicable.
  - Stream large inputs incrementally without unbounded memory allocation.
  - Keep library logic (`src/lib.rs`) decoupled from CLI argument parsing (`src/main.rs`).
  - Test valid flags, invalid arguments, stdin/stdout pipes, and non-zero failure paths using AAA + FIRST.

## 4. Known Gaps & Competitor Parity Checklist

- [ ] Ensure `tests/` CLI integration tests cover `--help`, invalid flags, and edge cases.
- [ ] Keep `README.md`, `STATUS.md`, and `wiki/` aligned with implemented flags only.

## 5. Mandatory Verification Gate

Run these checks before committing or marking any change done (never report a check as passing unless run on the final tree):

```sh
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo build
cargo test
```

When `[contract]` (`provides` or `depends_on`) changes, also run `make verify` in `SigmaOS`.

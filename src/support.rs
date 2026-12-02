//! SigmaOS support lifecycle — distro-style support program.
//!
//! Models which release pockets receive full support, security-only
//! fixes, or are end-of-life, mirroring how Linux distributions
//! publish support schedules. All dates are compared against an
//! injected "today" so tests are deterministic.

use serde::{Deserialize, Serialize};

/// Support level a pocket currently receives.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SupportLevel {
    /// Full support: updates + security fixes.
    Full,
    /// Security fixes only; no feature updates.
    SecurityOnly,
    /// End of life: no fixes provided.
    EndOfLife,
}

impl SupportLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Full => "full",
            Self::SecurityOnly => "security-only",
            Self::EndOfLife => "eol",
        }
    }
}

/// One pocket's support window.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupportWindow {
    /// Release-pocket name (stable/testing/unstable or a version pocket).
    pub pocket: String,
    /// Inclusive start date, `YYYY-MM-DD`.
    pub starts: String,
    /// Inclusive end-of-full-support date, `YYYY-MM-DD`.
    pub full_until: String,
    /// Inclusive end-of-security-support date, `YYYY-MM-DD`.
    /// Must be >= `full_until`.
    pub security_until: String,
}

impl SupportWindow {
    /// Validate date ordering. Dates are compared lexically, which is
    /// correct for zero-padded ISO `YYYY-MM-DD` strings.
    pub fn validate(&self) -> Result<(), String> {
        if self.pocket.trim().is_empty() {
            return Err("pocket name is empty".into());
        }
        if self.starts > self.full_until {
            return Err(format!(
                "{}: starts ({}) after full_until ({})",
                self.pocket, self.starts, self.full_until
            ));
        }
        if self.full_until > self.security_until {
            return Err(format!(
                "{}: full_until ({}) after security_until ({})",
                self.pocket, self.full_until, self.security_until
            ));
        }
        Ok(())
    }

    /// Support level on `today` (ISO date string).
    pub fn level_at(&self, today: &str) -> SupportLevel {
        if today < self.starts.as_str() {
            // Not yet released — treat as fully supported preview.
            return SupportLevel::Full;
        }
        if today <= self.full_until.as_str() {
            SupportLevel::Full
        } else if today <= self.security_until.as_str() {
            SupportLevel::SecurityOnly
        } else {
            SupportLevel::EndOfLife
        }
    }
}

/// A support schedule: ordered windows, one per pocket.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SupportSchedule {
    #[serde(default)]
    pub windows: Vec<SupportWindow>,
}

impl SupportSchedule {
    /// Add a window, rejecting overlaps and invalid ordering.
    pub fn add(&mut self, window: SupportWindow) -> Result<(), String> {
        window.validate()?;
        if self.windows.iter().any(|w| w.pocket == window.pocket) {
            return Err(format!("duplicate pocket: {}", window.pocket));
        }
        self.windows.push(window);
        Ok(())
    }

    /// Support level for a pocket on `today`; `EndOfLife` for unknown
    /// pockets (fail-safe: unknown releases get no support promise).
    pub fn level_for(&self, pocket: &str, today: &str) -> SupportLevel {
        self.windows
            .iter()
            .find(|w| w.pocket == pocket)
            .map(|w| w.level_at(today))
            .unwrap_or(SupportLevel::EndOfLife)
    }

    /// Pockets still receiving any support on `today`.
    pub fn supported_pockets(&self, today: &str) -> Vec<String> {
        let mut out: Vec<String> = self
            .windows
            .iter()
            .filter(|w| w.level_at(today) != SupportLevel::EndOfLife)
            .map(|w| w.pocket.clone())
            .collect();
        out.sort();
        out
    }

    /// Validate the whole schedule.
    pub fn validate(&self) -> Result<(), String> {
        for w in &self.windows {
            w.validate()?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(pocket: &str, starts: &str, full: &str, sec: &str) -> SupportWindow {
        SupportWindow {
            pocket: pocket.into(),
            starts: starts.into(),
            full_until: full.into(),
            security_until: sec.into(),
        }
    }

    #[test]
    fn window_levels_follow_dates() {
        // Arrange
        let w = window("stable", "2026-01-01", "2026-06-30", "2026-12-31");
        // Act & Assert
        assert_eq!(w.level_at("2026-03-01"), SupportLevel::Full);
        assert_eq!(w.level_at("2026-06-30"), SupportLevel::Full);
        assert_eq!(w.level_at("2026-07-01"), SupportLevel::SecurityOnly);
        assert_eq!(w.level_at("2026-12-31"), SupportLevel::SecurityOnly);
        assert_eq!(w.level_at("2027-01-01"), SupportLevel::EndOfLife);
        // Before release: treated as full (preview)
        assert_eq!(w.level_at("2025-12-31"), SupportLevel::Full);
    }

    #[test]
    fn window_validate_rejects_bad_ordering() {
        // Arrange
        let bad = window("x", "2026-06-01", "2026-01-01", "2026-12-31");
        // Act & Assert
        assert!(bad.validate().is_err());
        let bad2 = window("x", "2026-01-01", "2027-01-01", "2026-12-31");
        assert!(bad2.validate().is_err());
        let empty = window("  ", "2026-01-01", "2026-06-01", "2026-12-01");
        assert!(empty.validate().is_err());
    }

    #[test]
    fn schedule_add_rejects_duplicates() {
        // Arrange
        let mut s = SupportSchedule::default();
        s.add(window("stable", "2026-01-01", "2026-06-30", "2026-12-31"))
            .unwrap();
        // Act & Assert
        assert!(s
            .add(window("stable", "2027-01-01", "2027-06-30", "2027-12-31"))
            .is_err());
        assert_eq!(s.windows.len(), 1);
    }

    #[test]
    fn schedule_level_for_unknown_pocket_is_eol() {
        // Arrange
        let mut s = SupportSchedule::default();
        s.add(window("stable", "2026-01-01", "2026-06-30", "2026-12-31"))
            .unwrap();
        // Act & Assert
        assert_eq!(
            s.level_for("nonexistent", "2026-03-01"),
            SupportLevel::EndOfLife
        );
        assert_eq!(s.level_for("stable", "2026-03-01"), SupportLevel::Full);
    }

    #[test]
    fn supported_pockets_lists_non_eol() {
        // Arrange
        let mut s = SupportSchedule::default();
        s.add(window("old", "2024-01-01", "2024-06-30", "2024-12-31"))
            .unwrap();
        s.add(window("stable", "2026-01-01", "2026-06-30", "2026-12-31"))
            .unwrap();
        s.add(window("testing", "2026-06-01", "2027-06-30", "2028-12-31"))
            .unwrap();
        // Act
        let supported = s.supported_pockets("2026-08-01");
        // Assert: old is EOL, stable is security-only, testing is full
        assert_eq!(supported, vec!["stable".to_string(), "testing".to_string()]);
    }

    #[test]
    fn schedule_toml_roundtrip() {
        // Arrange
        let mut s = SupportSchedule::default();
        s.add(window("stable", "2026-01-01", "2026-06-30", "2026-12-31"))
            .unwrap();
        // Act
        let text = toml::to_string(&s).unwrap();
        let back: SupportSchedule = toml::from_str(&text).unwrap();
        // Assert
        assert_eq!(back.windows.len(), 1);
        assert_eq!(back.level_for("stable", "2026-03-01"), SupportLevel::Full);
    }
}

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::theme::ThemeName;
use crate::timer::TimerConfig;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub work_mins: u64,
    pub short_break_mins: u64,
    pub long_break_mins: u64,
    pub rounds_before_long_break: u32,
    pub daily_goal_sessions: u32,
    pub auto_start_breaks: bool,
    pub bell_enabled: bool,
    pub desktop_notifications: bool,
    pub theme: ThemeName,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            work_mins: 25,
            short_break_mins: 5,
            long_break_mins: 15,
            rounds_before_long_break: 4,
            daily_goal_sessions: 4,
            auto_start_breaks: false,
            bell_enabled: true,
            desktop_notifications: true,
            theme: ThemeName::Tomato,
        }
    }
}

impl AppConfig {
    pub fn default_path() -> Option<PathBuf> {
        dirs::config_dir().map(|dir| dir.join("fokust").join("config.toml"))
    }

    pub fn load_default() -> Self {
        Self::default_path()
            .map(|p| Self::load_from(&p))
            .unwrap_or_default()
    }

    pub fn load_from(path: &Path) -> Self {
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::default();
        };
        Self::parse_toml(&raw).unwrap_or_default()
    }

    pub fn parse_toml(raw: &str) -> Result<Self, toml::de::Error> {
        let parsed: Self = toml::from_str(raw)?;
        Ok(parsed.sanitized())
    }

    pub fn sanitized(mut self) -> Self {
        self.work_mins = self.work_mins.clamp(1, 180);
        self.short_break_mins = self.short_break_mins.clamp(1, 60);
        self.long_break_mins = self.long_break_mins.clamp(1, 90);
        self.rounds_before_long_break = self.rounds_before_long_break.clamp(1, 12);
        self.daily_goal_sessions = self.daily_goal_sessions.clamp(1, 24);
        self
    }

    pub fn to_timer_config(&self) -> TimerConfig {
        TimerConfig {
            work: Duration::from_secs(self.work_mins * 60),
            short_break: Duration::from_secs(self.short_break_mins * 60),
            long_break: Duration::from_secs(self.long_break_mins * 60),
            rounds_before_long_break: self.rounds_before_long_break,
        }
    }

    pub fn sample_toml() -> String {
        [
            "# fokust configuration",
            "work_mins = 25",
            "short_break_mins = 5",
            "long_break_mins = 15",
            "rounds_before_long_break = 4",
            "daily_goal_sessions = 4",
            "auto_start_breaks = false",
            "bell_enabled = true",
            "desktop_notifications = true",
            "# Options: tomato, everforest, catppuccin, mono",
            "theme = \"tomato\"",
            "",
        ]
        .join("\n")
    }

    /// Writes a starter config file if it does not already exist.
    /// Returns `Ok(true)` when created, or `Ok(false)` if already present.
    pub fn write_sample_to(path: &Path) -> std::io::Result<bool> {
        if path.exists() {
            return Ok(false);
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, Self::sample_toml())?;
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    #[test]
    fn partial_toml_merges_with_defaults() {
        let cfg = AppConfig::parse_toml(
            r#"
            work_mins = 50
            bell_enabled = false
            "#,
        )
        .unwrap();

        assert_eq!(cfg.work_mins, 50);
        assert_eq!(cfg.short_break_mins, 5);
        assert_eq!(cfg.long_break_mins, 15);
        assert_eq!(cfg.daily_goal_sessions, 4);
        assert!(!cfg.bell_enabled);
        assert_eq!(cfg.to_timer_config().work, Duration::from_secs(50 * 60));
    }

    #[test]
    fn clamps_out_of_range_values() {
        let cfg = AppConfig::parse_toml(
            r#"
            work_mins = 0
            short_break_mins = 500
            rounds_before_long_break = 0
            daily_goal_sessions = 99
            "#,
        )
        .unwrap();

        assert_eq!(cfg.work_mins, 1);
        assert_eq!(cfg.short_break_mins, 60);
        assert_eq!(cfg.rounds_before_long_break, 1);
        assert_eq!(cfg.daily_goal_sessions, 24);
    }

    #[test]
    fn loads_config_file_from_disk_and_falls_back_when_missing() {
        let unique = format!(
            "fokust-config-{}-{}.toml",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let path = std::env::temp_dir().join(unique);
        assert_eq!(AppConfig::load_from(&path), AppConfig::default());

        fs::write(&path, "work_mins = 45\ndaily_goal_sessions = 6\n").unwrap();
        let loaded = AppConfig::load_from(&path);
        let _ = fs::remove_file(&path);

        assert_eq!(loaded.work_mins, 45);
        assert_eq!(loaded.daily_goal_sessions, 6);
    }

    #[test]
    fn sample_toml_parses_to_default_config_and_does_not_overwrite() {
        let parsed = AppConfig::parse_toml(&AppConfig::sample_toml()).unwrap();
        assert_eq!(parsed, AppConfig::default());

        let unique = format!(
            "fokust-init-{}-{}.toml",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let path = std::env::temp_dir().join(unique);

        assert!(AppConfig::write_sample_to(&path).unwrap());
        assert!(!AppConfig::write_sample_to(&path).unwrap());
        let _ = fs::remove_file(&path);
    }
}

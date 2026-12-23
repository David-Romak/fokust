use clap::Parser;

use crate::config::AppConfig;
use crate::theme::ThemeName;

#[derive(Debug, Parser)]
#[command(
    name = "fokust",
    version,
    about = "Terminal focus timer and Pomodoro dashboard"
)]
pub struct Cli {
    /// Focus round length in minutes
    #[arg(short, long, value_parser = clap::value_parser!(u64).range(1..=180))]
    pub work: Option<u64>,

    /// Short break length in minutes
    #[arg(short, long, value_parser = clap::value_parser!(u64).range(1..=60))]
    pub short: Option<u64>,

    /// Long break length in minutes
    #[arg(short, long, value_parser = clap::value_parser!(u64).range(1..=90))]
    pub long: Option<u64>,

    /// Focus rounds before a long break
    #[arg(short, long, value_parser = clap::value_parser!(u32).range(1..=12))]
    pub rounds: Option<u32>,

    /// Daily focus session goal
    #[arg(short, long, value_parser = clap::value_parser!(u32).range(1..=24))]
    pub goal: Option<u32>,

    /// Color palette for the TUI
    #[arg(short, long, value_enum)]
    pub theme: Option<ThemeName>,

    /// Automatically start breaks after completing a focus round
    #[arg(long)]
    pub auto_break: bool,

    /// Disable terminal bell on phase completion
    #[arg(long)]
    pub no_bell: bool,

    /// Disable desktop notifications on phase completion
    #[arg(long)]
    pub no_notify: bool,

    /// Print saved focus stats summary and exit
    #[arg(long)]
    pub stats: bool,

    /// Write a default config.toml file and exit
    #[arg(long)]
    pub init_config: bool,
}

impl Cli {
    pub fn apply_to(&self, mut config: AppConfig) -> AppConfig {
        if let Some(work) = self.work {
            config.work_mins = work;
        }
        if let Some(short) = self.short {
            config.short_break_mins = short;
        }
        if let Some(long) = self.long {
            config.long_break_mins = long;
        }
        if let Some(rounds) = self.rounds {
            config.rounds_before_long_break = rounds;
        }
        if let Some(goal) = self.goal {
            config.daily_goal_sessions = goal;
        }
        if let Some(theme) = self.theme {
            config.theme = theme;
        }
        if self.auto_break {
            config.auto_start_breaks = true;
        }
        if self.no_bell {
            config.bell_enabled = false;
        }
        if self.no_notify {
            config.desktop_notifications = false;
        }
        config.sanitized()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_flags_preserves_loaded_config() {
        let cli = Cli::try_parse_from(["fokust"]).unwrap();
        let base = AppConfig {
            work_mins: 50,
            theme: ThemeName::Everforest,
            ..AppConfig::default()
        };
        assert_eq!(cli.apply_to(base.clone()), base);
    }

    #[test]
    fn cli_flags_override_config_file_values() {
        let cli = Cli::try_parse_from([
            "fokust",
            "--work",
            "45",
            "--short",
            "10",
            "--rounds",
            "3",
            "--theme",
            "catppuccin",
            "--auto-break",
            "--no-bell",
        ])
        .unwrap();

        let merged = cli.apply_to(AppConfig::default());
        assert_eq!(merged.work_mins, 45);
        assert_eq!(merged.short_break_mins, 10);
        assert_eq!(merged.rounds_before_long_break, 3);
        assert_eq!(merged.theme, ThemeName::Catppuccin);
        assert!(merged.auto_start_breaks);
        assert!(!merged.bell_enabled);
    }

    #[test]
    fn rejects_out_of_range_durations() {
        assert!(Cli::try_parse_from(["fokust", "--work", "0"]).is_err());
        assert!(Cli::try_parse_from(["fokust", "--short", "120"]).is_err());
    }
}

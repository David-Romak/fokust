use std::collections::HashSet;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use chrono::{Duration, Local, NaiveDate};
use serde::{Deserialize, Serialize};

const MAX_STORED_SESSIONS: usize = 2000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FocusSession {
    pub date: NaiveDate,
    pub duration_mins: u32,
    pub task_title: Option<String>,
    pub completed_at_unix: i64,
}

impl FocusSession {
    pub fn now(duration_mins: u32, task_title: Option<String>) -> Self {
        let now = Local::now();
        Self {
            date: now.date_naive(),
            duration_mins: duration_mins.max(1),
            task_title,
            completed_at_unix: now.timestamp(),
        }
    }
}

#[derive(Debug, Default, Clone, Serialize, Deserialize)]
pub struct SessionLog {
    #[serde(default)]
    sessions: Vec<FocusSession>,
}

impl SessionLog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn default_path() -> Option<PathBuf> {
        dirs::data_local_dir().map(|dir| dir.join("fokust").join("sessions.json"))
    }

    pub fn load_default() -> Self {
        Self::default_path()
            .map(|p| Self::load_from(&p))
            .unwrap_or_default()
    }

    pub fn load_from(path: &Path) -> Self {
        let Ok(raw) = fs::read_to_string(path) else {
            return Self::new();
        };
        serde_json::from_str(&raw).unwrap_or_default()
    }

    pub fn save_default(&self) -> io::Result<()> {
        let Some(path) = Self::default_path() else {
            return Ok(());
        };
        self.save_to(&path)
    }

    pub fn save_to(&self, path: &Path) -> io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let body = serde_json::to_string_pretty(self).map_err(io::Error::other)?;
        fs::write(path, body)
    }

    pub fn record(&mut self, session: FocusSession) {
        self.sessions.push(session);
        if self.sessions.len() > MAX_STORED_SESSIONS {
            let overflow = self.sessions.len() - MAX_STORED_SESSIONS;
            self.sessions.drain(0..overflow);
        }
    }

    pub fn today_sessions(&self, today: NaiveDate) -> usize {
        self.sessions.iter().filter(|s| s.date == today).count()
    }

    pub fn today_minutes(&self, today: NaiveDate) -> u32 {
        self.sessions
            .iter()
            .filter(|s| s.date == today)
            .map(|s| s.duration_mins)
            .sum()
    }

    pub fn total_sessions(&self) -> usize {
        self.sessions.len()
    }

    pub fn total_minutes(&self) -> u32 {
        self.sessions.iter().map(|s| s.duration_mins).sum()
    }

    /// Returns `(weekday_label, total_minutes)` buckets from 6 days ago through `today`.
    pub fn last_seven_days(&self, today: NaiveDate) -> Vec<(String, u64)> {
        (0..7)
            .rev()
            .map(|days_ago| {
                let day = today - Duration::days(days_ago);
                let mins: u64 = self
                    .sessions
                    .iter()
                    .filter(|s| s.date == day)
                    .map(|s| u64::from(s.duration_mins))
                    .sum();
                (day.format("%a").to_string(), mins)
            })
            .collect()
    }

    pub fn recent(&self, limit: usize) -> Vec<&FocusSession> {
        self.sessions.iter().rev().take(limit).collect()
    }

    /// Counts consecutive active days ending today, or ending yesterday when today
    /// has not had a completed session yet.
    pub fn current_streak(&self, today: NaiveDate) -> u32 {
        let days: HashSet<NaiveDate> = self.sessions.iter().map(|s| s.date).collect();
        let mut cursor = if days.contains(&today) {
            today
        } else if days.contains(&(today - Duration::days(1))) {
            today - Duration::days(1)
        } else {
            return 0;
        };

        let mut streak = 0;
        while days.contains(&cursor) {
            streak += 1;
            cursor -= Duration::days(1);
        }
        streak
    }
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn session_on(y: i32, m: u32, d: u32, mins: u32) -> FocusSession {
        FocusSession {
            date: NaiveDate::from_ymd_opt(y, m, d).unwrap(),
            duration_mins: mins,
            task_title: Some("deep work".to_string()),
            completed_at_unix: 1_798_000_000,
        }
    }

    #[test]
    fn calculates_daily_totals_and_streaks_with_yesterday_grace() {
        let mut log = SessionLog::new();
        let today = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();

        log.record(session_on(2026, 12, 19, 25));
        log.record(session_on(2026, 12, 20, 25));
        log.record(session_on(2026, 12, 21, 30));
        log.record(session_on(2026, 12, 21, 25));

        // Yesterday is active so streak remains intact before today's first session.
        assert_eq!(log.current_streak(today), 3);
        assert_eq!(log.today_sessions(today), 0);
        assert_eq!(log.today_minutes(today), 0);

        log.record(session_on(2026, 12, 22, 25));
        assert_eq!(log.current_streak(today), 4);
        assert_eq!(log.today_sessions(today), 1);
        assert_eq!(log.today_minutes(today), 25);

        // Two-day gap resets streak to zero.
        let later = NaiveDate::from_ymd_opt(2026, 12, 24).unwrap();
        assert_eq!(log.current_streak(later), 0);
    }

    #[test]
    fn aggregates_last_seven_days_oldest_to_newest() {
        let mut log = SessionLog::new();
        let today = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();

        log.record(session_on(2026, 12, 16, 20));
        log.record(session_on(2026, 12, 21, 25));
        log.record(session_on(2026, 12, 21, 25));
        log.record(session_on(2026, 12, 22, 30));

        let buckets = log.last_seven_days(today);
        assert_eq!(buckets.len(), 7);
        assert_eq!(buckets[0].1, 20); // Dec 16
        assert_eq!(buckets[5].1, 50); // Dec 21
        assert_eq!(buckets[6], ("Tue".to_string(), 30)); // Dec 22
        assert_eq!(log.total_sessions(), 4);
        assert_eq!(log.total_minutes(), 100);
        assert_eq!(log.recent(2).len(), 2);
        assert_eq!(log.recent(1)[0].duration_mins, 30);
    }

    #[test]
    fn roundtrips_session_log_json_on_disk() {
        let unique = format!(
            "fokust-sessions-{}-{}.json",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let path = std::env::temp_dir().join(unique);

        let mut log = SessionLog::new();
        log.record(session_on(2026, 12, 22, 25));
        log.record(session_on(2026, 12, 22, 15));
        log.save_to(&path).unwrap();

        let loaded = SessionLog::load_from(&path);
        let _ = fs::remove_file(&path);

        let today = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
        assert_eq!(loaded.today_sessions(today), 2);
        assert_eq!(loaded.today_minutes(today), 40);
    }
}

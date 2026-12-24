use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::config::AppConfig;
use crate::stats::{FocusSession, SessionLog};
use crate::tasks::TaskList;
use crate::theme::ThemeName;
use crate::timer::{Phase, PomodoroTimer};

const MAX_TASK_TITLE_CHARS: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    AddingTask,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TabView {
    Timer,
    Stats,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PhaseCompletion {
    pub finished: Phase,
    pub next: Phase,
}

pub struct App {
    pub timer: PomodoroTimer,
    pub tasks: TaskList,
    pub stats: SessionLog,
    pub active_tab: TabView,
    pub daily_goal_sessions: u32,
    pub auto_start_breaks: bool,
    pub theme: ThemeName,
    pub show_help: bool,
    pub input_mode: InputMode,
    pub task_draft: String,
    pub bell_enabled: bool,
    pub desktop_notifications: bool,
    pub should_quit: bool,
    persist_storage: bool,
}

impl App {
    pub fn from_config(config: AppConfig) -> Self {
        Self::with_storage(
            config,
            TaskList::load_default(),
            SessionLog::load_default(),
            true,
        )
    }

    pub fn with_storage(
        config: AppConfig,
        tasks: TaskList,
        stats: SessionLog,
        persist_storage: bool,
    ) -> Self {
        let config = config.sanitized();
        Self {
            timer: PomodoroTimer::new(config.to_timer_config()),
            tasks,
            stats,
            active_tab: TabView::Timer,
            daily_goal_sessions: config.daily_goal_sessions,
            auto_start_breaks: config.auto_start_breaks,
            theme: config.theme,
            show_help: false,
            input_mode: InputMode::Normal,
            task_draft: String::new(),
            bell_enabled: config.bell_enabled,
            desktop_notifications: config.desktop_notifications,
            should_quit: false,
            persist_storage,
        }
    }

    pub fn toggle_tab(&mut self) {
        self.active_tab = match self.active_tab {
            TabView::Timer => TabView::Stats,
            TabView::Stats => TabView::Timer,
        };
    }

    fn save_tasks(&self) {
        if self.persist_storage {
            let _ = self.tasks.save_default();
        }
    }

    fn save_stats(&self) {
        if self.persist_storage {
            let _ = self.stats.save_default();
        }
    }

    /// Advances the timer and returns completion metadata on the tick a phase ends.
    pub fn tick(&mut self, now: Instant) -> Option<PhaseCompletion> {
        let finished = self.timer.tick(now)?;
        let next = self.timer.next_phase();

        if finished == Phase::Work {
            let active_title = self.tasks.active_task().map(|t| t.title.clone());
            let mins = ((self.timer.phase_duration().as_secs() + 30) / 60).max(1) as u32;
            self.stats.record(FocusSession::now(mins, active_title));
            self.save_stats();

            self.tasks.increment_active_pomodoro();
            self.save_tasks();

            if self.auto_start_breaks {
                self.timer.advance_phase();
                self.timer.start_or_resume(now);
            }
        }

        Some(PhaseCompletion { finished, next })
    }

    pub fn handle_key(&mut self, key: KeyEvent, now: Instant) {
        if key.kind != KeyEventKind::Press {
            return;
        }

        if matches!(
            (key.code, key.modifiers),
            (KeyCode::Char('c'), KeyModifiers::CONTROL)
        ) {
            self.should_quit = true;
            return;
        }

        if self.show_help {
            if matches!(
                key.code,
                KeyCode::Esc | KeyCode::Char('?') | KeyCode::Char('q')
            ) {
                self.show_help = false;
            }
            return;
        }

        match self.input_mode {
            InputMode::AddingTask => self.handle_task_input(key),
            InputMode::Normal => self.handle_normal_key(key, now),
        }
    }

    fn handle_task_input(&mut self, key: KeyEvent) {
        match (key.code, key.modifiers) {
            (KeyCode::Esc, _) => {
                self.task_draft.clear();
                self.input_mode = InputMode::Normal;
            }
            (KeyCode::Enter, _) => {
                if self.tasks.add(&self.task_draft).is_some() {
                    self.save_tasks();
                }
                self.task_draft.clear();
                self.input_mode = InputMode::Normal;
            }
            (KeyCode::Char('u'), KeyModifiers::CONTROL) => {
                self.task_draft.clear();
            }
            (KeyCode::Char('w'), KeyModifiers::CONTROL)
            | (KeyCode::Backspace, KeyModifiers::ALT) => {
                delete_last_word(&mut self.task_draft);
            }
            (KeyCode::Backspace, _) => {
                self.task_draft.pop();
            }
            (KeyCode::Char(ch), m)
                if !m.contains(KeyModifiers::CONTROL)
                    && self.task_draft.chars().count() < MAX_TASK_TITLE_CHARS =>
            {
                self.task_draft.push(ch);
            }
            _ => {}
        }
    }

    fn handle_normal_key(&mut self, key: KeyEvent, now: Instant) {
        match (key.code, key.modifiers) {
            (KeyCode::Char('?'), _) => self.show_help = true,
            (KeyCode::Char('q'), _) => self.should_quit = true,
            (KeyCode::Esc, _) => {
                if self.active_tab == TabView::Stats {
                    self.active_tab = TabView::Timer;
                } else {
                    self.should_quit = true;
                }
            }
            (KeyCode::Tab, _) => self.toggle_tab(),
            (KeyCode::Char('1'), _) => self.active_tab = TabView::Timer,
            (KeyCode::Char('2'), _) => self.active_tab = TabView::Stats,
            (KeyCode::Char(' '), _) => self.timer.toggle(now),
            (KeyCode::Char('r'), _) => self.timer.reset(),
            (KeyCode::Char('s'), _) => self.timer.skip(),
            (KeyCode::Char('+') | KeyCode::Char('='), _) => self.timer.adjust_duration(60, now),
            (KeyCode::Char('-'), _) => self.timer.adjust_duration(-60, now),
            (KeyCode::Char('b'), _) => self.bell_enabled = !self.bell_enabled,
            (KeyCode::Char('a'), _) => self.auto_start_breaks = !self.auto_start_breaks,
            (KeyCode::Char('t'), _) => self.theme = self.theme.next(),
            (KeyCode::Char('n'), _) if self.active_tab == TabView::Timer => {
                self.task_draft.clear();
                self.input_mode = InputMode::AddingTask;
            }
            (KeyCode::Char('j') | KeyCode::Down, _) if self.active_tab == TabView::Timer => {
                self.tasks.select_next();
            }
            (KeyCode::Char('k') | KeyCode::Up, _) if self.active_tab == TabView::Timer => {
                self.tasks.select_prev();
            }
            (KeyCode::Enter, _) if self.active_tab == TabView::Timer => {
                self.tasks.activate_selected();
                self.save_tasks();
            }
            (KeyCode::Char('x'), _) if self.active_tab == TabView::Timer => {
                self.tasks.toggle_selected();
                self.save_tasks();
            }
            (KeyCode::Char('d'), _) if self.active_tab == TabView::Timer => {
                self.tasks.delete_selected();
                self.save_tasks();
            }
            (KeyCode::Char('c'), _) if self.active_tab == TabView::Timer => {
                self.tasks.clear_done();
                self.save_tasks();
            }
            _ => {}
        }
    }
}

fn delete_last_word(buf: &mut String) {
    while buf.ends_with(char::is_whitespace) {
        buf.pop();
    }
    while let Some(ch) = buf.chars().next_back() {
        if ch.is_whitespace() {
            break;
        }
        buf.pop();
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::timer::TimerStatus;

    fn test_app(config: AppConfig) -> App {
        App::with_storage(config, TaskList::new(), SessionLog::new(), false)
    }

    #[test]
    fn routes_timer_and_bell_shortcuts() {
        let mut app = test_app(AppConfig::default());
        let t0 = Instant::now();

        app.handle_key(KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE), t0);
        assert_eq!(app.timer.status(), TimerStatus::Running);

        app.handle_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::NONE), t0);
        assert!(!app.bell_enabled);

        app.handle_key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE), t0);
        assert!(app.auto_start_breaks);

        app.handle_key(KeyEvent::new(KeyCode::Char('+'), KeyModifiers::NONE), t0);
        assert_eq!(app.timer.remaining(t0), Duration::from_secs(26 * 60));

        app.handle_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE), t0);
        assert!(app.should_quit);
    }

    #[test]
    fn adds_task_via_inline_input_mode() {
        let mut app = test_app(AppConfig::default());
        let t0 = Instant::now();

        app.handle_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE), t0);
        assert_eq!(app.input_mode, InputMode::AddingTask);

        for ch in "ship v1".chars() {
            app.handle_key(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE), t0);
        }
        app.handle_key(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE), t0);

        assert_eq!(app.input_mode, InputMode::Normal);
        assert_eq!(app.tasks.items().len(), 1);
        assert_eq!(app.tasks.active_task().unwrap().title, "ship v1");
    }

    #[test]
    fn task_input_handles_cancel_editing_and_length_cap() {
        let mut app = test_app(AppConfig::default());
        let t0 = Instant::now();

        app.handle_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE), t0);
        for ch in "refactor ui layout ".chars() {
            app.handle_key(KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE), t0);
        }
        app.handle_key(KeyEvent::new(KeyCode::Char('w'), KeyModifiers::CONTROL), t0);
        assert_eq!(app.task_draft, "refactor ui ");

        app.handle_key(KeyEvent::new(KeyCode::Char('u'), KeyModifiers::CONTROL), t0);
        assert!(app.task_draft.is_empty());

        for _ in 0..(MAX_TASK_TITLE_CHARS + 15) {
            app.handle_key(KeyEvent::new(KeyCode::Char('a'), KeyModifiers::NONE), t0);
        }
        assert_eq!(app.task_draft.chars().count(), MAX_TASK_TITLE_CHARS);

        app.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE), t0);
        assert_eq!(app.input_mode, InputMode::Normal);
        assert!(app.task_draft.is_empty());
        assert!(app.tasks.items().is_empty());
    }

    #[test]
    fn finishing_work_phase_increments_active_task_pomodoros() {
        let cfg = AppConfig {
            work_mins: 1,
            short_break_mins: 1,
            ..AppConfig::default()
        };
        let mut app = test_app(cfg);
        app.tasks.add("finish api");
        let t0 = Instant::now();

        app.timer.toggle(t0);
        let done = app.tick(t0 + Duration::from_secs(60)).unwrap();
        assert_eq!(done.finished, Phase::Work);
        assert_eq!(done.next, Phase::ShortBreak);
        assert_eq!(app.tasks.active_task().unwrap().pomodoros, 1);

        // Short break completion should not increment task pomodoros.
        app.timer.toggle(t0 + Duration::from_secs(60));
        let brk = app.tick(t0 + Duration::from_secs(120)).unwrap();
        assert_eq!(brk.finished, Phase::ShortBreak);
        assert_eq!(app.tasks.active_task().unwrap().pomodoros, 1);
    }

    #[test]
    fn auto_start_breaks_immediately_runs_break_after_work() {
        let cfg = AppConfig {
            work_mins: 1,
            short_break_mins: 1,
            auto_start_breaks: true,
            ..AppConfig::default()
        };
        let mut app = test_app(cfg);
        app.tasks.add("review pr");
        let t0 = Instant::now();

        app.timer.toggle(t0);
        let event = app.tick(t0 + Duration::from_secs(60)).unwrap();
        assert_eq!(event.finished, Phase::Work);
        assert_eq!(event.next, Phase::ShortBreak);
        assert_eq!(app.timer.phase(), Phase::ShortBreak);
        assert_eq!(app.timer.status(), TimerStatus::Running);
        assert_eq!(app.tasks.active_task().unwrap().pomodoros, 1);
    }

    #[test]
    fn switches_between_timer_and_stats_tabs() {
        let mut app = test_app(AppConfig::default());
        let t0 = Instant::now();

        assert_eq!(app.active_tab, TabView::Timer);
        app.handle_key(KeyEvent::new(KeyCode::Tab, KeyModifiers::NONE), t0);
        assert_eq!(app.active_tab, TabView::Stats);

        // Esc on Stats returns to Timer instead of quitting.
        app.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE), t0);
        assert_eq!(app.active_tab, TabView::Timer);
        assert!(!app.should_quit);

        app.handle_key(KeyEvent::new(KeyCode::Char('2'), KeyModifiers::NONE), t0);
        assert_eq!(app.active_tab, TabView::Stats);
        app.handle_key(KeyEvent::new(KeyCode::Char('1'), KeyModifiers::NONE), t0);
        assert_eq!(app.active_tab, TabView::Timer);
    }

    #[test]
    fn help_modal_intercepts_keys_until_dismissed() {
        let mut app = test_app(AppConfig::default());
        let t0 = Instant::now();

        app.handle_key(KeyEvent::new(KeyCode::Char('?'), KeyModifiers::NONE), t0);
        assert!(app.show_help);

        // Keys behind the modal must not start the timer or open task input.
        app.handle_key(KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE), t0);
        app.handle_key(KeyEvent::new(KeyCode::Char('n'), KeyModifiers::NONE), t0);
        assert_eq!(app.timer.status(), TimerStatus::Idle);
        assert_eq!(app.input_mode, InputMode::Normal);

        app.handle_key(KeyEvent::new(KeyCode::Esc, KeyModifiers::NONE), t0);
        assert!(!app.show_help);
        assert!(!app.should_quit);
    }

    #[test]
    fn full_cycle_reaches_long_break_and_logs_all_sessions() {
        let cfg = AppConfig {
            work_mins: 1,
            short_break_mins: 1,
            long_break_mins: 2,
            rounds_before_long_break: 2,
            ..AppConfig::default()
        };
        let mut app = test_app(cfg);
        app.tasks.add("build release");
        let mut t = Instant::now();

        // Round 1 work -> short break
        app.handle_key(KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE), t);
        t += Duration::from_secs(60);
        let r1 = app.tick(t).unwrap();
        assert_eq!(r1.finished, Phase::Work);
        assert_eq!(r1.next, Phase::ShortBreak);

        // Advance and complete short break
        app.handle_key(KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE), t);
        assert_eq!(app.timer.phase(), Phase::ShortBreak);
        t += Duration::from_secs(60);
        assert_eq!(app.tick(t).unwrap().finished, Phase::ShortBreak);

        // Round 2 work -> long break
        app.handle_key(KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE), t);
        assert_eq!(app.timer.phase(), Phase::Work);
        t += Duration::from_secs(60);
        let r2 = app.tick(t).unwrap();
        assert_eq!(r2.finished, Phase::Work);
        assert_eq!(r2.next, Phase::LongBreak);

        let today = chrono::Local::now().date_naive();
        assert_eq!(app.tasks.active_task().unwrap().pomodoros, 2);
        assert_eq!(app.stats.total_sessions(), 2);
        assert_eq!(app.stats.today_minutes(today), 2);
        assert_eq!(app.stats.current_streak(today), 1);
    }

    #[test]
    fn skipping_work_does_not_log_session_or_increment_task() {
        let mut app = test_app(AppConfig::default());
        app.tasks.add("triage issues");
        let t0 = Instant::now();

        app.handle_key(KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE), t0);
        app.handle_key(
            KeyEvent::new(KeyCode::Char('s'), KeyModifiers::NONE),
            t0 + Duration::from_secs(30),
        );

        assert_eq!(app.timer.phase(), Phase::ShortBreak);
        assert_eq!(app.stats.total_sessions(), 0);
        assert_eq!(app.tasks.active_task().unwrap().pomodoros, 0);
    }

    #[test]
    fn completing_task_mid_session_logs_unassigned_focus_round() {
        let cfg = AppConfig {
            work_mins: 1,
            ..AppConfig::default()
        };
        let mut app = test_app(cfg);
        app.tasks.add("quick fix");
        let t0 = Instant::now();

        app.handle_key(KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE), t0);
        app.handle_key(
            KeyEvent::new(KeyCode::Char('x'), KeyModifiers::NONE),
            t0 + Duration::from_secs(10),
        );
        assert!(app.tasks.active_task().is_none());

        assert!(app.tick(t0 + Duration::from_secs(60)).is_some());
        assert_eq!(app.stats.total_sessions(), 1);
        assert_eq!(app.stats.recent(1)[0].task_title, None);
        assert_eq!(app.tasks.items()[0].pomodoros, 0);
    }
}

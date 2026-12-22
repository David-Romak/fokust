use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::config::AppConfig;
use crate::stats::{FocusSession, SessionLog};
use crate::tasks::TaskList;
use crate::timer::{Phase, PomodoroTimer, TimerConfig};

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

pub struct App {
    pub timer: PomodoroTimer,
    pub tasks: TaskList,
    pub stats: SessionLog,
    pub active_tab: TabView,
    pub daily_goal_sessions: u32,
    pub input_mode: InputMode,
    pub task_draft: String,
    pub bell_enabled: bool,
    pub should_quit: bool,
    persist_storage: bool,
}

impl App {
    pub fn from_config(config: AppConfig) -> Self {
        let config = config.sanitized();
        Self::with_storage(
            config.to_timer_config(),
            config.daily_goal_sessions,
            config.bell_enabled,
            TaskList::load_default(),
            SessionLog::load_default(),
            true,
        )
    }

    pub fn with_storage(
        timer_config: TimerConfig,
        daily_goal_sessions: u32,
        bell_enabled: bool,
        tasks: TaskList,
        stats: SessionLog,
        persist_storage: bool,
    ) -> Self {
        Self {
            timer: PomodoroTimer::new(timer_config),
            tasks,
            stats,
            active_tab: TabView::Timer,
            daily_goal_sessions: daily_goal_sessions.max(1),
            input_mode: InputMode::Normal,
            task_draft: String::new(),
            bell_enabled,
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

    /// Advances the timer and returns `true` when the terminal bell should ring.
    pub fn tick(&mut self, now: Instant) -> bool {
        let Some(finished) = self.timer.tick(now) else {
            return false;
        };

        if finished == Phase::Work {
            let active_title = self.tasks.active_task().map(|t| t.title.clone());
            let mins = ((self.timer.phase_duration().as_secs() + 30) / 60).max(1) as u32;
            self.stats.record(FocusSession::now(mins, active_title));
            self.save_stats();

            self.tasks.increment_active_pomodoro();
            self.save_tasks();
        }

        self.bell_enabled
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

    fn test_app(config: TimerConfig) -> App {
        App::with_storage(config, 4, true, TaskList::new(), SessionLog::new(), false)
    }

    #[test]
    fn routes_timer_and_bell_shortcuts() {
        let mut app = test_app(TimerConfig::default());
        let t0 = Instant::now();

        app.handle_key(KeyEvent::new(KeyCode::Char(' '), KeyModifiers::NONE), t0);
        assert_eq!(app.timer.status(), TimerStatus::Running);

        app.handle_key(KeyEvent::new(KeyCode::Char('b'), KeyModifiers::NONE), t0);
        assert!(!app.bell_enabled);

        app.handle_key(KeyEvent::new(KeyCode::Char('+'), KeyModifiers::NONE), t0);
        assert_eq!(app.timer.remaining(t0), Duration::from_secs(26 * 60));

        app.handle_key(KeyEvent::new(KeyCode::Char('q'), KeyModifiers::NONE), t0);
        assert!(app.should_quit);
    }

    #[test]
    fn adds_task_via_inline_input_mode() {
        let mut app = test_app(TimerConfig::default());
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
        let mut app = test_app(TimerConfig::default());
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
        let cfg = TimerConfig {
            work: Duration::from_secs(10),
            short_break: Duration::from_secs(5),
            long_break: Duration::from_secs(15),
            rounds_before_long_break: 4,
        };
        let mut app = test_app(cfg);
        app.tasks.add("finish api");
        let t0 = Instant::now();

        app.timer.toggle(t0);
        assert!(app.tick(t0 + Duration::from_secs(10)));
        assert_eq!(app.tasks.active_task().unwrap().pomodoros, 1);

        // Short break completion should not increment task pomodoros.
        app.timer.toggle(t0 + Duration::from_secs(10));
        assert!(app.tick(t0 + Duration::from_secs(15)));
        assert_eq!(app.tasks.active_task().unwrap().pomodoros, 1);
    }

    #[test]
    fn switches_between_timer_and_stats_tabs() {
        let mut app = test_app(TimerConfig::default());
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
}

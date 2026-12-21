use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::tasks::TaskList;
use crate::timer::{PomodoroTimer, TimerConfig};

const MAX_TASK_TITLE_CHARS: usize = 80;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    Normal,
    AddingTask,
}

pub struct App {
    pub timer: PomodoroTimer,
    pub tasks: TaskList,
    pub input_mode: InputMode,
    pub task_draft: String,
    pub bell_enabled: bool,
    pub should_quit: bool,
}

impl App {
    pub fn new(config: TimerConfig) -> Self {
        Self {
            timer: PomodoroTimer::new(config),
            tasks: TaskList::new(),
            input_mode: InputMode::Normal,
            task_draft: String::new(),
            bell_enabled: true,
            should_quit: false,
        }
    }

    /// Advances the timer and returns `true` when the terminal bell should ring.
    pub fn tick(&mut self, now: Instant) -> bool {
        self.timer.tick(now).is_some() && self.bell_enabled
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
                self.tasks.add(&self.task_draft);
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
            (KeyCode::Char('q'), _) | (KeyCode::Esc, _) => self.should_quit = true,
            (KeyCode::Char(' '), _) => self.timer.toggle(now),
            (KeyCode::Char('r'), _) => self.timer.reset(),
            (KeyCode::Char('s'), _) => self.timer.skip(),
            (KeyCode::Char('+') | KeyCode::Char('='), _) => self.timer.adjust_duration(60, now),
            (KeyCode::Char('-'), _) => self.timer.adjust_duration(-60, now),
            (KeyCode::Char('b'), _) => self.bell_enabled = !self.bell_enabled,
            (KeyCode::Char('n'), _) => {
                self.task_draft.clear();
                self.input_mode = InputMode::AddingTask;
            }
            (KeyCode::Char('j') | KeyCode::Down, _) => self.tasks.select_next(),
            (KeyCode::Char('k') | KeyCode::Up, _) => self.tasks.select_prev(),
            (KeyCode::Enter, _) => self.tasks.activate_selected(),
            (KeyCode::Char('x'), _) => self.tasks.toggle_selected(),
            (KeyCode::Char('d'), _) => self.tasks.delete_selected(),
            (KeyCode::Char('c'), _) => self.tasks.clear_done(),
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

    #[test]
    fn routes_timer_and_bell_shortcuts() {
        let mut app = App::new(TimerConfig::default());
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
        let mut app = App::new(TimerConfig::default());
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
        let mut app = App::new(TimerConfig::default());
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
}

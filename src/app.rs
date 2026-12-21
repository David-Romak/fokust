use std::time::Instant;

use crossterm::event::{KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::timer::{PomodoroTimer, TimerConfig};

pub struct App {
    pub timer: PomodoroTimer,
    pub bell_enabled: bool,
    pub should_quit: bool,
}

impl App {
    pub fn new(config: TimerConfig) -> Self {
        Self {
            timer: PomodoroTimer::new(config),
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

        match (key.code, key.modifiers) {
            (KeyCode::Char('q'), _) | (KeyCode::Esc, _) => self.should_quit = true,
            (KeyCode::Char('c'), KeyModifiers::CONTROL) => self.should_quit = true,
            (KeyCode::Char(' '), _) | (KeyCode::Enter, _) => self.timer.toggle(now),
            (KeyCode::Char('r'), _) => self.timer.reset(),
            (KeyCode::Char('s'), _) => self.timer.skip(),
            (KeyCode::Char('+') | KeyCode::Char('='), _) => self.timer.adjust_duration(60, now),
            (KeyCode::Char('-'), _) => self.timer.adjust_duration(-60, now),
            (KeyCode::Char('b'), _) => self.bell_enabled = !self.bell_enabled,
            _ => {}
        }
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
}

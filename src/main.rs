mod app;
mod clock;
mod config;
mod notify;
mod stats;
mod tasks;
mod theme;
mod timer;
mod ui;

use std::io;
use std::time::{Duration, Instant};

use crossterm::event::{self, Event};
use ratatui::DefaultTerminal;

use app::App;
use config::AppConfig;

fn main() -> io::Result<()> {
    let config = AppConfig::load_default();
    let mut terminal = ratatui::init();
    let result = run(&mut terminal, config);
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal, config: AppConfig) -> io::Result<()> {
    let mut app = App::from_config(config);

    while !app.should_quit {
        let now = Instant::now();
        if let Some(done) = app.tick(now) {
            notify::notify_phase_complete(
                done.finished,
                done.next,
                app.bell_enabled,
                app.desktop_notifications,
            );
        }

        terminal.draw(|frame| ui::draw(frame, &app, now))?;

        if event::poll(Duration::from_millis(100))?
            && let Event::Key(key) = event::read()?
        {
            app.handle_key(key, Instant::now());
        }
    }

    Ok(())
}

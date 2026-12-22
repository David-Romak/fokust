mod app;
mod clock;
mod config;
mod stats;
mod tasks;
mod timer;
mod ui;

use std::io::{self, Write};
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
        if app.tick(now) {
            ring_bell();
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

fn ring_bell() {
    let mut out = io::stdout();
    let _ = out.write_all(b"\x07");
    let _ = out.flush();
}

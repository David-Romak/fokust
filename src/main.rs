mod app;
mod cli;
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

use chrono::Local;
use clap::Parser;
use crossterm::event::{self, Event};
use ratatui::DefaultTerminal;

use app::App;
use cli::Cli;
use config::AppConfig;
use stats::SessionLog;

fn main() -> io::Result<()> {
    let args = Cli::parse();

    if args.init_config {
        init_config()?;
        return Ok(());
    }

    let config = args.apply_to(AppConfig::load_default());

    if args.stats {
        print_stats(config.daily_goal_sessions);
        return Ok(());
    }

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

fn init_config() -> io::Result<()> {
    let Some(path) = AppConfig::default_path() else {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            "could not determine user config directory",
        ));
    };

    if AppConfig::write_sample_to(&path)? {
        println!("Created default config at {}", path.display());
    } else {
        println!("Config already exists at {}", path.display());
    }
    Ok(())
}

fn print_stats(daily_goal: u32) {
    let log = SessionLog::load_default();
    let today = Local::now().date_naive();

    if log.total_sessions() == 0 {
        println!("No completed focus sessions yet. Run `fokust` to start a session.");
        return;
    }

    println!("fokust stats");
    println!(
        "  Today: {}m ({}/{} goal) | Streak: {}d | All-time: {}m ({} sessions)",
        log.today_minutes(today),
        log.today_sessions(today),
        daily_goal,
        log.current_streak(today),
        log.total_minutes(),
        log.total_sessions(),
    );

    println!("\nLast 7 days:");
    let buckets = log.last_seven_days(today);
    let max_mins = buckets.iter().map(|(_, m)| *m).max().unwrap_or(1).max(1);
    for (day, mins) in buckets {
        let bar_len = ((mins * 20) / max_mins) as usize;
        let bar = "█".repeat(bar_len);
        println!("  {day}  {mins:>3}m  {bar}");
    }

    let recent = log.recent(5);
    if !recent.is_empty() {
        println!("\nRecent sessions:");
        for s in recent {
            let task = s.task_title.as_deref().unwrap_or("—");
            println!(
                "  {}  {:>3}m  {task}",
                s.date.format("%Y-%m-%d"),
                s.duration_mins
            );
        }
    }
}

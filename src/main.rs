mod clock;
mod timer;

use std::io::{self, Write};
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Gauge, Padding, Paragraph};
use ratatui::{DefaultTerminal, Frame};

use timer::{Phase, PomodoroTimer, TimerConfig, TimerStatus};

fn main() -> io::Result<()> {
    let mut terminal = ratatui::init();
    let result = run(&mut terminal);
    ratatui::restore();
    result
}

fn run(terminal: &mut DefaultTerminal) -> io::Result<()> {
    let mut timer = PomodoroTimer::new(TimerConfig::default());
    let mut bell_enabled = true;

    loop {
        let now = Instant::now();
        if timer.tick(now).is_some() && bell_enabled {
            ring_bell();
        }

        terminal.draw(|frame| draw(frame, &timer, bell_enabled, now))?;

        if !event::poll(Duration::from_millis(100))? {
            continue;
        }

        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind != KeyEventKind::Press {
            continue;
        }

        match (key.code, key.modifiers) {
            (KeyCode::Char('q'), _) | (KeyCode::Esc, _) => break,
            (KeyCode::Char('c'), KeyModifiers::CONTROL) => break,
            (KeyCode::Char(' '), _) | (KeyCode::Enter, _) => timer.toggle(Instant::now()),
            (KeyCode::Char('r'), _) => timer.reset(),
            (KeyCode::Char('s'), _) => timer.skip(),
            (KeyCode::Char('+') | KeyCode::Char('='), _) => {
                timer.adjust_duration(60, Instant::now())
            }
            (KeyCode::Char('-'), _) => timer.adjust_duration(-60, Instant::now()),
            (KeyCode::Char('b'), _) => bell_enabled = !bell_enabled,
            _ => {}
        }
    }

    Ok(())
}

fn ring_bell() {
    let mut out = io::stdout();
    let _ = out.write_all(b"\x07");
    let _ = out.flush();
}

fn draw(frame: &mut Frame, timer: &PomodoroTimer, bell_enabled: bool, now: Instant) {
    let area = centered_rect(72, 17, frame.area());

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(9),
            Constraint::Length(3),
            Constraint::Length(2),
        ])
        .split(area);

    let accent = phase_color(timer.phase());
    let (status_label, status_color) = match timer.status() {
        TimerStatus::Idle => ("READY", Color::DarkGray),
        TimerStatus::Running => ("RUNNING", accent),
        TimerStatus::Paused => ("PAUSED", Color::Yellow),
        TimerStatus::Finished => ("DONE", Color::Green),
    };

    let bell_label = if bell_enabled {
        "bell: on"
    } else {
        "bell: off"
    };
    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            "fokust",
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        Span::styled(
            format!("[{}]", timer.phase().label()),
            Style::default().fg(accent),
        ),
        Span::raw("   "),
        Span::styled(
            status_label,
            Style::default()
                .fg(status_color)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("   "),
        Span::styled(
            format!("completed: {}", timer.completed_work_rounds()),
            Style::default().fg(Color::DarkGray),
        ),
        Span::raw("   "),
        Span::styled(bell_label, Style::default().fg(Color::DarkGray)),
    ]))
    .block(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(Style::default().fg(Color::DarkGray)),
    );
    frame.render_widget(header, chunks[0]);

    let clock_color = match timer.status() {
        TimerStatus::Paused => Color::Yellow,
        TimerStatus::Finished => Color::Green,
        _ => accent,
    };

    let mut hero_lines: Vec<Line> = clock::render_big_countdown(timer.remaining(now))
        .into_iter()
        .map(|row| {
            Line::from(Span::styled(
                row,
                Style::default()
                    .fg(clock_color)
                    .add_modifier(Modifier::BOLD),
            ))
        })
        .collect();

    hero_lines.push(Line::raw(""));
    let dots = clock::format_round_dots(timer.current_cycle_completed(), timer.rounds_per_cycle());
    let subline = if timer.status() == TimerStatus::Finished {
        Line::from(Span::styled(
            format!(
                "{} complete — press Space for {}",
                timer.phase().label(),
                timer.next_phase().label()
            ),
            Style::default()
                .fg(Color::Green)
                .add_modifier(Modifier::BOLD),
        ))
    } else {
        Line::from(vec![
            Span::styled(dots, Style::default().fg(accent)),
            Span::styled(
                format!(
                    "   cycle {}/{}",
                    timer.current_cycle_completed(),
                    timer.rounds_per_cycle()
                ),
                Style::default().fg(Color::DarkGray),
            ),
        ])
    };
    hero_lines.push(subline);

    let hero = Paragraph::new(hero_lines)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .padding(Padding::vertical(1)),
        );
    frame.render_widget(hero, chunks[1]);

    let ratio = timer.progress(now);
    let pct = (ratio * 100.0).round() as u16;
    let gauge = Gauge::default()
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray)),
        )
        .gauge_style(Style::default().fg(accent))
        .ratio(ratio)
        .label(format!("{pct}%"));
    frame.render_widget(gauge, chunks[2]);

    let footer = Paragraph::new(Line::from(vec![
        Span::styled("Space", Style::default().fg(accent)),
        Span::raw(" start/pause  "),
        Span::styled("+/-", Style::default().fg(accent)),
        Span::raw(" ±1m  "),
        Span::styled("r", Style::default().fg(accent)),
        Span::raw(" reset  "),
        Span::styled("s", Style::default().fg(accent)),
        Span::raw(" skip  "),
        Span::styled("b", Style::default().fg(accent)),
        Span::raw(" bell  "),
        Span::styled("q", Style::default().fg(accent)),
        Span::raw(" quit"),
    ]))
    .alignment(Alignment::Center)
    .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(footer, chunks[3]);
}

fn phase_color(phase: Phase) -> Color {
    match phase {
        Phase::Work => Color::LightRed,
        Phase::ShortBreak => Color::Green,
        Phase::LongBreak => Color::Cyan,
    }
}

fn centered_rect(max_width: u16, max_height: u16, area: Rect) -> Rect {
    let width = area.width.min(max_width);
    let height = area.height.min(max_height);
    let x = area.x + area.width.saturating_sub(width) / 2;
    let y = area.y + area.height.saturating_sub(height) / 2;
    Rect::new(x, y, width, height)
}

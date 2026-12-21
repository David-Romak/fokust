use std::time::Instant;

use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Gauge, List, ListItem, Padding, Paragraph};

use crate::app::{App, InputMode};
use crate::clock;
use crate::timer::{Phase, TimerStatus};

pub fn draw(frame: &mut Frame, app: &App, now: Instant) {
    let area = centered_rect(100, 20, frame.area());

    let outer = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(12),
            Constraint::Length(2),
        ])
        .split(area);

    let accent = phase_color(app.timer.phase());
    draw_header(frame, app, accent, outer[0]);

    let body_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
        .split(outer[1]);

    draw_timer_pane(frame, app, accent, now, body_cols[0]);
    draw_tasks_pane(frame, app, accent, body_cols[1]);
    draw_footer(frame, app, accent, outer[2]);
}

fn draw_header(frame: &mut Frame, app: &App, accent: Color, area: Rect) {
    let timer = &app.timer;
    let (status_label, status_color) = match timer.status() {
        TimerStatus::Idle => ("READY", Color::DarkGray),
        TimerStatus::Running => ("RUNNING", accent),
        TimerStatus::Paused => ("PAUSED", Color::Yellow),
        TimerStatus::Finished => ("DONE", Color::Green),
    };

    let bell_label = if app.bell_enabled {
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
    frame.render_widget(header, area);
}

fn draw_timer_pane(frame: &mut Frame, app: &App, accent: Color, now: Instant, area: Rect) {
    let timer = &app.timer;
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Min(10), Constraint::Length(3)])
        .split(area);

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
                "{} complete — Space for {}",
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

    hero_lines.push(Line::raw(""));
    let active_line = match app.tasks.active_task() {
        Some(task) => Line::from(vec![
            Span::styled("focusing: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                task.title.as_str(),
                Style::default()
                    .fg(Color::White)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        None => Line::from(Span::styled(
            "no active task — press n to add one",
            Style::default().fg(Color::DarkGray),
        )),
    };
    hero_lines.push(active_line);

    let hero = Paragraph::new(hero_lines)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .padding(Padding::vertical(1))
                .title(" Timer "),
        );
    frame.render_widget(hero, chunks[0]);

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
    frame.render_widget(gauge, chunks[1]);
}

fn draw_tasks_pane(frame: &mut Frame, app: &App, accent: Color, area: Rect) {
    let adding = app.input_mode == InputMode::AddingTask;
    let chunks = if adding {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(5), Constraint::Length(3)])
            .split(area)
    } else {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(5)])
            .split(area)
    };

    let done_count = app.tasks.items().iter().filter(|t| t.done).count();
    let title = format!(" Tasks ({done_count}/{}) ", app.tasks.items().len());

    let list_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray))
        .padding(Padding::horizontal(1))
        .title(title);

    if app.tasks.items().is_empty() {
        let empty = Paragraph::new("Queue is empty.\nPress n to add a focus task.")
            .style(Style::default().fg(Color::DarkGray))
            .block(list_block);
        frame.render_widget(empty, chunks[0]);
    } else {
        let selected = app.tasks.selected_index();
        let active_id = app.tasks.active_id();

        let items: Vec<ListItem> = app
            .tasks
            .items()
            .iter()
            .enumerate()
            .map(|(idx, task)| {
                let is_selected = selected == Some(idx);
                let is_active = active_id == Some(task.id);

                let prefix = if is_active { "▶ " } else { "  " };
                let check = if task.done { "[x] " } else { "[ ] " };

                let mut text_style = if task.done {
                    Style::default()
                        .fg(Color::DarkGray)
                        .add_modifier(Modifier::CROSSED_OUT)
                } else if is_active {
                    Style::default().fg(accent).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::White)
                };

                if is_selected {
                    text_style = text_style.add_modifier(Modifier::REVERSED);
                }

                ListItem::new(Line::from(vec![
                    Span::styled(prefix, Style::default().fg(accent)),
                    Span::styled(check, text_style),
                    Span::styled(task.title.as_str(), text_style),
                ]))
            })
            .collect();

        let list = List::new(items).block(list_block);
        frame.render_widget(list, chunks[0]);
    }

    if adding {
        let input = Paragraph::new(Line::from(vec![
            Span::styled("> ", Style::default().fg(accent)),
            Span::styled(app.task_draft.as_str(), Style::default().fg(Color::White)),
        ]))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(accent))
                .title(" New task "),
        );
        frame.render_widget(input, chunks[1]);
    }
}

fn draw_footer(frame: &mut Frame, app: &App, accent: Color, area: Rect) {
    let line = match app.input_mode {
        InputMode::AddingTask => Line::from(vec![
            Span::styled("Enter", Style::default().fg(accent)),
            Span::raw(" save task   "),
            Span::styled("Esc", Style::default().fg(accent)),
            Span::raw(" cancel"),
        ]),
        InputMode::Normal => Line::from(vec![
            Span::styled("Space", Style::default().fg(accent)),
            Span::raw(" start/pause  "),
            Span::styled("+/-", Style::default().fg(accent)),
            Span::raw(" ±1m  "),
            Span::styled("r", Style::default().fg(accent)),
            Span::raw(" reset  "),
            Span::styled("s", Style::default().fg(accent)),
            Span::raw(" skip  "),
            Span::styled("n", Style::default().fg(accent)),
            Span::raw(" task  "),
            Span::styled("Enter", Style::default().fg(accent)),
            Span::raw(" focus  "),
            Span::styled("x", Style::default().fg(accent)),
            Span::raw(" done  "),
            Span::styled("d", Style::default().fg(accent)),
            Span::raw(" del  "),
            Span::styled("q", Style::default().fg(accent)),
            Span::raw(" quit"),
        ]),
    };

    let footer = Paragraph::new(line)
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(footer, area);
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

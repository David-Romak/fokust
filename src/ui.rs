use std::time::Instant;

use chrono::Local;
use ratatui::Frame;
use ratatui::layout::{Alignment, Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{
    Bar, BarChart, BarGroup, Block, Borders, Gauge, List, ListItem, ListState, Padding, Paragraph,
};

use crate::app::{App, InputMode, TabView};
use crate::clock;
use crate::timer::{Phase, TimerStatus};

const NARROW_STACK_WIDTH: u16 = 88;

pub fn draw(frame: &mut Frame, app: &App, now: Instant) {
    let stacked = app.active_tab == TabView::Timer && frame.area().width < NARROW_STACK_WIDTH;
    let max_height = if app.active_tab == TabView::Stats {
        24
    } else if stacked {
        28
    } else {
        20
    };
    let area = centered_rect(100, max_height, frame.area());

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

    match app.active_tab {
        TabView::Timer => {
            let (timer_area, tasks_area) = split_main_panes(outer[1]);
            draw_timer_pane(frame, app, accent, now, timer_area);
            draw_tasks_pane(frame, app, accent, tasks_area);
        }
        TabView::Stats => draw_stats_view(frame, app, accent, outer[1]),
    }

    draw_footer(frame, app, accent, outer[2]);
}

pub fn split_main_panes(area: Rect) -> (Rect, Rect) {
    if area.width < NARROW_STACK_WIDTH {
        let rows = Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Length(15), Constraint::Min(6)])
            .split(area);
        (rows[0], rows[1])
    } else {
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(58), Constraint::Percentage(42)])
            .split(area);
        (cols[0], cols[1])
    }
}

fn draw_header(frame: &mut Frame, app: &App, accent: Color, area: Rect) {
    let timer = &app.timer;
    let (status_label, status_color) = match timer.status() {
        TimerStatus::Idle => ("READY", Color::DarkGray),
        TimerStatus::Running => ("RUNNING", accent),
        TimerStatus::Paused => ("PAUSED", Color::Yellow),
        TimerStatus::Finished => ("DONE", Color::Green),
    };

    let today = Local::now().date_naive();
    let today_mins = app.stats.today_minutes(today);
    let today_count = app.stats.today_sessions(today);
    let streak = app.stats.current_streak(today);
    let auto_label = if app.auto_start_breaks {
        "auto: on"
    } else {
        "auto: off"
    };
    let bell_label = if app.bell_enabled {
        "bell: on"
    } else {
        "bell: off"
    };

    let timer_tab_style = if app.active_tab == TabView::Timer {
        Style::default()
            .fg(Color::Black)
            .bg(accent)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };
    let stats_tab_style = if app.active_tab == TabView::Stats {
        Style::default()
            .fg(Color::Black)
            .bg(accent)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::DarkGray)
    };

    let header = Paragraph::new(Line::from(vec![
        Span::styled(
            "fokust",
            Style::default().fg(accent).add_modifier(Modifier::BOLD),
        ),
        Span::raw("  "),
        Span::styled(" 1 Timer ", timer_tab_style),
        Span::raw(" "),
        Span::styled(" 2 Stats ", stats_tab_style),
        Span::raw("   "),
        Span::styled(
            format!("[{}]", timer.phase().label()),
            Style::default().fg(accent),
        ),
        Span::raw(" "),
        Span::styled(
            status_label,
            Style::default()
                .fg(status_color)
                .add_modifier(Modifier::BOLD),
        ),
        Span::raw("   "),
        Span::styled(
            format!("today: {today_count} ({today_mins}m)"),
            Style::default().fg(Color::DarkGray),
        ),
        Span::raw("  "),
        Span::styled(
            format!("streak: {streak}d"),
            Style::default().fg(Color::DarkGray),
        ),
        Span::raw("  "),
        Span::styled(auto_label, Style::default().fg(Color::DarkGray)),
        Span::raw("  "),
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

    let max_title_chars = chunks[0].width.saturating_sub(16) as usize;
    let active_line = match app.tasks.active_task() {
        Some(task) => Line::from(vec![
            Span::styled("focusing: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                truncate_with_ellipsis(&task.title, max_title_chars.max(8)),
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

    let timer_title = match timer.completed_work_rounds() {
        0 => " Timer ".to_string(),
        n => format!(" Timer ({n} this run) "),
    };
    let vpad = if chunks[0].height >= 12 { 1 } else { 0 };
    let hero = Paragraph::new(hero_lines)
        .alignment(Alignment::Center)
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .padding(Padding::vertical(vpad))
                .title(timer_title),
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
            .constraints([Constraint::Min(4), Constraint::Length(3)])
            .split(area)
    } else {
        Layout::default()
            .direction(Direction::Vertical)
            .constraints([Constraint::Min(4)])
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
        let active_id = app.tasks.active_id();
        let max_item_chars = list_block.inner(chunks[0]).width.saturating_sub(7) as usize;

        let items: Vec<ListItem> = app
            .tasks
            .items()
            .iter()
            .map(|task| {
                let is_active = active_id == Some(task.id);
                let prefix = if is_active { "▶ " } else { "  " };
                let check = if task.done { "[x] " } else { "[ ] " };
                let badge = if task.pomodoros > 0 {
                    format!(" ({})", task.pomodoros)
                } else {
                    String::new()
                };

                let text_style = if task.done {
                    Style::default()
                        .fg(Color::DarkGray)
                        .add_modifier(Modifier::CROSSED_OUT)
                } else if is_active {
                    Style::default().fg(accent).add_modifier(Modifier::BOLD)
                } else {
                    Style::default().fg(Color::White)
                };

                let reserved = badge.chars().count();
                let label = truncate_with_ellipsis(
                    &task.title,
                    max_item_chars.saturating_sub(reserved).max(6),
                );
                let mut spans = vec![
                    Span::styled(prefix, Style::default().fg(accent)),
                    Span::styled(check, text_style),
                    Span::styled(label, text_style),
                ];
                if !badge.is_empty() {
                    spans.push(Span::styled(badge, Style::default().fg(Color::DarkGray)));
                }
                ListItem::new(Line::from(spans))
            })
            .collect();

        let list = List::new(items)
            .block(list_block)
            .highlight_style(Style::default().add_modifier(Modifier::REVERSED));

        let mut list_state = ListState::default();
        list_state.select(app.tasks.selected_index());
        frame.render_stateful_widget(list, chunks[0], &mut list_state);
    }

    if adding {
        let input_block = Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(accent))
            .title(" New task ");
        let inner_width = input_block.inner(chunks[1]).width.saturating_sub(3) as usize;
        let visible_draft = visible_tail(&app.task_draft, inner_width.max(4));

        let input = Paragraph::new(Line::from(vec![
            Span::styled("> ", Style::default().fg(accent)),
            Span::styled(visible_draft, Style::default().fg(Color::White)),
            Span::styled("█", Style::default().fg(accent)),
        ]))
        .block(input_block);
        frame.render_widget(input, chunks[1]);
    }
}

fn draw_stats_view(frame: &mut Frame, app: &App, accent: Color, area: Rect) {
    let today = Local::now().date_naive();
    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(4),
            Constraint::Min(8),
            Constraint::Length(7),
        ])
        .split(area);

    let top_cols = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Percentage(55), Constraint::Percentage(45)])
        .split(rows[0]);

    let today_sessions = app.stats.today_sessions(today);
    let today_mins = app.stats.today_minutes(today);
    let streak = app.stats.current_streak(today);
    let total_sessions = app.stats.total_sessions();
    let total_mins = app.stats.total_minutes();

    let summary = Paragraph::new(vec![
        Line::from(vec![
            Span::styled("Today: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{today_mins}m ({today_sessions} runs)"),
                Style::default().fg(accent).add_modifier(Modifier::BOLD),
            ),
            Span::raw("   "),
            Span::styled("Streak: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{streak}d"),
                Style::default()
                    .fg(Color::Green)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(vec![
            Span::styled("All-time: ", Style::default().fg(Color::DarkGray)),
            Span::styled(
                format!("{total_mins}m across {total_sessions} sessions"),
                Style::default().fg(Color::White),
            ),
        ]),
    ])
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::DarkGray))
            .padding(Padding::horizontal(1))
            .title(" Overview "),
    );
    frame.render_widget(summary, top_cols[0]);

    let goal = app.daily_goal_sessions.max(1);
    let goal_ratio = (today_sessions as f64 / f64::from(goal)).clamp(0.0, 1.0);
    let goal_gauge = Gauge::default()
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .title(format!(" Daily Goal ({today_sessions}/{goal}) ")),
        )
        .gauge_style(Style::default().fg(Color::Green))
        .ratio(goal_ratio)
        .label(format!("{:.0}%", goal_ratio * 100.0));
    frame.render_widget(goal_gauge, top_cols[1]);

    let buckets = app.stats.last_seven_days(today);
    let bars: Vec<Bar> = buckets
        .iter()
        .map(|(label, mins)| {
            Bar::default()
                .label(Line::from(label.as_str()))
                .value(*mins)
                .text_value(format!("{mins}m"))
                .style(Style::default().fg(accent))
                .value_style(
                    Style::default()
                        .fg(Color::White)
                        .add_modifier(Modifier::BOLD),
                )
        })
        .collect();

    let chart = BarChart::default()
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::DarkGray))
                .padding(Padding::horizontal(1))
                .title(" Last 7 Days (focus minutes) "),
        )
        .data(BarGroup::default().bars(&bars))
        .bar_width(7)
        .bar_gap(2);
    frame.render_widget(chart, rows[1]);

    let recent = app.stats.recent(5);
    let recent_block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(Color::DarkGray))
        .padding(Padding::horizontal(1))
        .title(" Recent Sessions ");

    let recent_lines: Vec<Line> = if recent.is_empty() {
        vec![Line::from(Span::styled(
            "No completed focus sessions yet. Finish a focus round to log your first entry.",
            Style::default().fg(Color::DarkGray),
        ))]
    } else {
        recent
            .into_iter()
            .map(|s| {
                let task = s.task_title.as_deref().unwrap_or("—");
                Line::from(vec![
                    Span::styled(
                        format!("{}  ", s.date.format("%Y-%m-%d")),
                        Style::default().fg(Color::DarkGray),
                    ),
                    Span::styled(
                        format!("{:>3}m  ", s.duration_mins),
                        Style::default().fg(accent).add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(task, Style::default().fg(Color::White)),
                ])
            })
            .collect()
    };
    frame.render_widget(Paragraph::new(recent_lines).block(recent_block), rows[2]);
}

fn draw_footer(frame: &mut Frame, app: &App, accent: Color, area: Rect) {
    let line = match (app.active_tab, app.input_mode) {
        (_, InputMode::AddingTask) => Line::from(vec![
            Span::styled("Enter", Style::default().fg(accent)),
            Span::raw(" save  "),
            Span::styled("Ctrl+W", Style::default().fg(accent)),
            Span::raw(" del word  "),
            Span::styled("Ctrl+U", Style::default().fg(accent)),
            Span::raw(" clear  "),
            Span::styled("Esc", Style::default().fg(accent)),
            Span::raw(" cancel"),
        ]),
        (TabView::Stats, _) => Line::from(vec![
            Span::styled("Tab / Esc", Style::default().fg(accent)),
            Span::raw(" timer  "),
            Span::styled("Space", Style::default().fg(accent)),
            Span::raw(" start/pause  "),
            Span::styled("q", Style::default().fg(accent)),
            Span::raw(" quit"),
        ]),
        (TabView::Timer, InputMode::Normal) => Line::from(vec![
            Span::styled("Space", Style::default().fg(accent)),
            Span::raw(" start/pause  "),
            Span::styled("Tab", Style::default().fg(accent)),
            Span::raw(" stats  "),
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
            Span::styled("q", Style::default().fg(accent)),
            Span::raw(" quit"),
        ]),
    };

    let footer = Paragraph::new(line)
        .alignment(Alignment::Center)
        .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(footer, area);
}

fn truncate_with_ellipsis(text: &str, max_chars: usize) -> String {
    let count = text.chars().count();
    if count <= max_chars {
        return text.to_string();
    }
    if max_chars <= 1 {
        return "…".to_string();
    }
    let mut out: String = text.chars().take(max_chars - 1).collect();
    out.push('…');
    out
}

fn visible_tail(text: &str, max_chars: usize) -> &str {
    let count = text.chars().count();
    if count <= max_chars {
        return text;
    }
    let skip = count - max_chars;
    let byte_idx = text
        .char_indices()
        .nth(skip)
        .map(|(i, _)| i)
        .unwrap_or(text.len());
    &text[byte_idx..]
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stacks_panes_vertically_on_narrow_terminals() {
        let (timer, tasks) = split_main_panes(Rect::new(0, 0, 72, 24));
        assert_eq!(timer.x, tasks.x);
        assert!(tasks.y >= timer.y + timer.height);

        let (wide_timer, wide_tasks) = split_main_panes(Rect::new(0, 0, 100, 20));
        assert_eq!(wide_timer.y, wide_tasks.y);
        assert!(wide_tasks.x >= wide_timer.x + wide_timer.width);
    }

    #[test]
    fn truncates_long_labels_and_keeps_input_tail_visible() {
        assert_eq!(truncate_with_ellipsis("short", 10), "short");
        assert_eq!(truncate_with_ellipsis("refactor timer", 9), "refactor…");
        assert_eq!(visible_tail("abcdefghij", 4), "ghij");
    }
}

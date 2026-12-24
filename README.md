# fokust

A terminal Pomodoro timer and focus dashboard built in Rust with `ratatui` and `crossterm`.

## Features

- Drift-free Pomodoro countdown (`focus`, `short break`, `long break`) with a 5-line block-digit clock, progress gauge, and cycle dots
- Live phase adjustments (`+/-` by 1 minute), optional auto-start breaks (`a`), terminal bell (`b`), and best-effort desktop notifications (`notify-send` / `osascript`)
- Attached task queue with inline input, active focus task tracking, per-task Pomodoro counts, and JSON persistence
- Stats tab (`Tab`) with daily goal progress, consecutive-day streak counter, 7-day focus minutes bar chart, and recent session log
- TOML configuration (`--init-config`), CLI flag overrides, quick terminal stats view (`--stats`), 4 built-in themes, and a `?` keybindings overlay
- Responsive layout that stacks vertically on narrow terminals and shows a compact countdown if resized below `40x14`

## Build & Install

Requires Rust 1.85+ (Edition 2024).

```bash
cargo run --release
```

Or install locally:

```bash
cargo install --path .
fokust
```

## Usage

```bash
fokust                                    # default 25m/5m/15m Pomodoro
fokust -w 50 -s 10 -l 20 -r 3             # custom intervals and cycle length
fokust -t everforest --auto-break         # start with Everforest theme and auto breaks
fokust --stats                            # print focus stats without opening the TUI
fokust --init-config                      # write a starter config.toml
```

## Configuration

Run `fokust --init-config` to generate a starter file in your OS config directory (for example `~/.config/fokust/config.toml` on Linux). Any omitted fields fall back to defaults, and CLI flags override config values for that run.

```toml
work_mins = 25
short_break_mins = 5
long_break_mins = 15
rounds_before_long_break = 4
daily_goal_sessions = 4
auto_start_breaks = false
bell_enabled = true
desktop_notifications = true
# Options: tomato, everforest, catppuccin, mono
theme = "tomato"
```

Tasks and completed sessions are stored as JSON in your OS local data directory (for example `~/.local/share/fokust/tasks.json` and `sessions.json`).

## Keybindings

| Key | Action |
|---|---|
| `Space` | Start, pause, or advance a finished phase |
| `+` / `-` | Adjust active phase duration by ±1 minute |
| `r` / `s` | Reset current phase / skip to next phase |
| `a` / `b` | Toggle auto-start breaks / terminal bell |
| `n` | Add a new task (`Ctrl+W` delete word, `Ctrl+U` clear) |
| `j` / `k` (`↑` / `↓`) | Navigate task queue |
| `Enter` | Set or clear the active focus task |
| `x` / `d` / `c` | Toggle task done / delete task / clear completed tasks |
| `Tab` / `1` / `2` | Switch between Timer and Stats tabs |
| `t` | Cycle color theme |
| `?` | Toggle keybindings help modal |
| `Esc` / `q` / `Ctrl+C` | Close modal, return from Stats, or quit |

## Tests

```bash
cargo test
```

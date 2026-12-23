use clap::ValueEnum;
use ratatui::style::Color;
use serde::{Deserialize, Serialize};

use crate::timer::Phase;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum ThemeName {
    #[default]
    Tomato,
    Everforest,
    Catppuccin,
    Mono,
}

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub work: Color,
    pub short_break: Color,
    pub long_break: Color,
    pub paused: Color,
    pub done: Color,
    pub text: Color,
    pub muted: Color,
    pub border: Color,
    pub tab_fg: Color,
}

impl Palette {
    pub fn phase_color(self, phase: Phase) -> Color {
        match phase {
            Phase::Work => self.work,
            Phase::ShortBreak => self.short_break,
            Phase::LongBreak => self.long_break,
        }
    }
}

impl ThemeName {
    pub fn label(self) -> &'static str {
        match self {
            ThemeName::Tomato => "tomato",
            ThemeName::Everforest => "everforest",
            ThemeName::Catppuccin => "catppuccin",
            ThemeName::Mono => "mono",
        }
    }

    pub fn next(self) -> Self {
        match self {
            ThemeName::Tomato => ThemeName::Everforest,
            ThemeName::Everforest => ThemeName::Catppuccin,
            ThemeName::Catppuccin => ThemeName::Mono,
            ThemeName::Mono => ThemeName::Tomato,
        }
    }

    pub fn palette(self) -> Palette {
        match self {
            ThemeName::Tomato => Palette {
                work: Color::LightRed,
                short_break: Color::Green,
                long_break: Color::Cyan,
                paused: Color::Yellow,
                done: Color::Green,
                text: Color::White,
                muted: Color::DarkGray,
                border: Color::DarkGray,
                tab_fg: Color::Black,
            },
            ThemeName::Everforest => Palette {
                work: Color::Rgb(230, 126, 128),
                short_break: Color::Rgb(167, 192, 128),
                long_break: Color::Rgb(127, 187, 179),
                paused: Color::Rgb(219, 188, 127),
                done: Color::Rgb(167, 192, 128),
                text: Color::Rgb(211, 198, 170),
                muted: Color::Rgb(133, 146, 137),
                border: Color::Rgb(102, 112, 105),
                tab_fg: Color::Rgb(45, 53, 59),
            },
            ThemeName::Catppuccin => Palette {
                work: Color::Rgb(243, 139, 168),
                short_break: Color::Rgb(166, 227, 161),
                long_break: Color::Rgb(137, 220, 235),
                paused: Color::Rgb(249, 226, 175),
                done: Color::Rgb(166, 227, 161),
                text: Color::Rgb(205, 214, 244),
                muted: Color::Rgb(108, 112, 134),
                border: Color::Rgb(88, 91, 112),
                tab_fg: Color::Rgb(30, 30, 46),
            },
            ThemeName::Mono => Palette {
                work: Color::White,
                short_break: Color::Gray,
                long_break: Color::Gray,
                paused: Color::Gray,
                done: Color::White,
                text: Color::White,
                muted: Color::DarkGray,
                border: Color::DarkGray,
                tab_fg: Color::Black,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cycles_through_all_built_in_themes() {
        let mut theme = ThemeName::Tomato;
        for (expected, name) in [
            (ThemeName::Everforest, "everforest"),
            (ThemeName::Catppuccin, "catppuccin"),
            (ThemeName::Mono, "mono"),
            (ThemeName::Tomato, "tomato"),
        ] {
            theme = theme.next();
            assert_eq!(theme, expected);
            assert_eq!(theme.label(), name);
        }
    }
}

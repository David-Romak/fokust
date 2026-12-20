use std::time::Duration;

pub const CLOCK_HEIGHT: usize = 5;

const DIGIT_0: [&str; CLOCK_HEIGHT] = ["█████", "█   █", "█   █", "█   █", "█████"];
const DIGIT_1: [&str; CLOCK_HEIGHT] = ["  ██ ", " ███ ", "  ██ ", "  ██ ", "█████"];
const DIGIT_2: [&str; CLOCK_HEIGHT] = ["█████", "    █", "█████", "█    ", "█████"];
const DIGIT_3: [&str; CLOCK_HEIGHT] = ["█████", "    █", "█████", "    █", "█████"];
const DIGIT_4: [&str; CLOCK_HEIGHT] = ["█   █", "█   █", "█████", "    █", "    █"];
const DIGIT_5: [&str; CLOCK_HEIGHT] = ["█████", "█    ", "█████", "    █", "█████"];
const DIGIT_6: [&str; CLOCK_HEIGHT] = ["█████", "█    ", "█████", "█   █", "█████"];
const DIGIT_7: [&str; CLOCK_HEIGHT] = ["█████", "    █", "   █ ", "  █  ", "  █  "];
const DIGIT_8: [&str; CLOCK_HEIGHT] = ["█████", "█   █", "█████", "█   █", "█████"];
const DIGIT_9: [&str; CLOCK_HEIGHT] = ["█████", "█   █", "█████", "    █", "█████"];
const COLON: [&str; CLOCK_HEIGHT] = ["   ", " █ ", "   ", " █ ", "   "];
const SPACE: [&str; CLOCK_HEIGHT] = ["   ", "   ", "   ", "   ", "   "];

/// Formats remaining time as `MM:SS`, rounding partial seconds up so `00:00` only
/// appears once the countdown has actually reached zero.
pub fn format_countdown(remaining: Duration) -> String {
    let total_secs = remaining.as_secs() + u64::from(remaining.subsec_nanos() > 0);
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    format!("{mins:02}:{secs:02}")
}

pub fn render_big_countdown(remaining: Duration) -> [String; CLOCK_HEIGHT] {
    render_big_text(&format_countdown(remaining))
}

pub fn render_big_text(text: &str) -> [String; CLOCK_HEIGHT] {
    let mut rows = std::array::from_fn(|_| String::new());

    for (idx, ch) in text.chars().enumerate() {
        let glyph = glyph_for(ch);
        for row in 0..CLOCK_HEIGHT {
            if idx > 0 {
                rows[row].push(' ');
            }
            rows[row].push_str(glyph[row]);
        }
    }

    rows
}

pub fn format_round_dots(completed: u32, total: u32) -> String {
    let total = total.max(1);
    (0..total)
        .map(|i| if i < completed { "●" } else { "○" })
        .collect::<Vec<_>>()
        .join(" ")
}

fn glyph_for(ch: char) -> &'static [&'static str; CLOCK_HEIGHT] {
    match ch {
        '0' => &DIGIT_0,
        '1' => &DIGIT_1,
        '2' => &DIGIT_2,
        '3' => &DIGIT_3,
        '4' => &DIGIT_4,
        '5' => &DIGIT_5,
        '6' => &DIGIT_6,
        '7' => &DIGIT_7,
        '8' => &DIGIT_8,
        '9' => &DIGIT_9,
        ':' => &COLON,
        _ => &SPACE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn countdown_rounds_subsecond_remainders_up() {
        assert_eq!(format_countdown(Duration::ZERO), "00:00");
        assert_eq!(format_countdown(Duration::from_millis(1)), "00:01");
        assert_eq!(format_countdown(Duration::from_millis(1500)), "00:02");
        assert_eq!(format_countdown(Duration::from_secs(25 * 60)), "25:00");
        assert_eq!(
            format_countdown(Duration::from_secs(105 * 60 + 5)),
            "105:05"
        );
    }

    #[test]
    fn every_digit_glyph_has_uniform_row_width() {
        for ch in "0123456789:".chars() {
            let glyph = glyph_for(ch);
            let expected = if ch == ':' { 3 } else { 5 };
            for row in glyph {
                assert_eq!(row.chars().count(), expected, "mismatch on glyph '{ch}'");
            }
        }
    }

    #[test]
    fn big_countdown_rows_have_equal_display_width() {
        let rows = render_big_countdown(Duration::from_secs(25 * 60));
        let width = rows[0].chars().count();
        // 4 digits * 5 + 1 colon * 3 + 4 gaps * 1 = 27 columns
        assert_eq!(width, 27);
        for row in &rows {
            assert_eq!(row.chars().count(), width);
        }
    }

    #[test]
    fn round_dots_mark_completed_and_remaining_rounds() {
        assert_eq!(format_round_dots(0, 4), "○ ○ ○ ○");
        assert_eq!(format_round_dots(2, 4), "● ● ○ ○");
        assert_eq!(format_round_dots(4, 4), "● ● ● ●");
    }
}

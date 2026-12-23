use std::io::{self, Write};

use crate::timer::Phase;

pub fn format_notification(finished: Phase, next: Phase) -> (&'static str, String) {
    match finished {
        Phase::Work => (
            "Focus round complete",
            format!("Time for a {}.", next.label()),
        ),
        Phase::ShortBreak | Phase::LongBreak => (
            "Break finished",
            "Ready to start the next focus round.".to_string(),
        ),
    }
}

pub fn notify_phase_complete(finished: Phase, next: Phase, bell: bool, desktop: bool) {
    if bell {
        ring_bell();
    }
    if desktop {
        let (title, body) = format_notification(finished, next);
        send_desktop(title, &body);
    }
}

fn ring_bell() {
    let mut out = io::stdout();
    let _ = out.write_all(b"\x07");
    let _ = out.flush();
}

#[cfg(target_os = "linux")]
fn send_desktop(title: &str, body: &str) {
    use std::process::{Command, Stdio};

    let _ = Command::new("notify-send")
        .args(["-a", "fokust", title, body])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

#[cfg(target_os = "macos")]
fn send_desktop(title: &str, body: &str) {
    use std::process::{Command, Stdio};

    let escaped_title = title.replace('"', "\\\"");
    let escaped_body = body.replace('"', "\\\"");
    let script = format!("display notification \"{escaped_body}\" with title \"{escaped_title}\"");
    let _ = Command::new("osascript")
        .args(["-e", &script])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn();
}

#[cfg(not(any(target_os = "linux", target_os = "macos")))]
fn send_desktop(_title: &str, _body: &str) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_phase_completion_messages() {
        let (title, body) = format_notification(Phase::Work, Phase::ShortBreak);
        assert_eq!(title, "Focus round complete");
        assert!(body.contains("short break"));

        let (_, long_body) = format_notification(Phase::Work, Phase::LongBreak);
        assert!(long_body.contains("long break"));

        let (break_title, break_body) = format_notification(Phase::ShortBreak, Phase::Work);
        assert_eq!(break_title, "Break finished");
        assert!(break_body.contains("focus"));
    }
}

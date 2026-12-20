mod timer;

use std::time::Instant;

use timer::{PomodoroTimer, TimerConfig};

fn main() {
    let timer = PomodoroTimer::new(TimerConfig::default());
    let rem = timer.remaining(Instant::now()).as_secs();
    println!(
        "fokust — {} ({:02}:{:02}), {} rounds per cycle",
        timer.phase().label(),
        rem / 60,
        rem % 60,
        timer.rounds_per_cycle(),
    );
}

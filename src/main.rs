mod clock;
mod timer;

use std::time::Instant;

use timer::{PomodoroTimer, TimerConfig};

fn main() {
    let timer = PomodoroTimer::new(TimerConfig::default());
    let rem = timer.remaining(Instant::now());

    println!(
        "fokust — {}  {}",
        timer.phase().label(),
        clock::format_round_dots(timer.current_cycle_completed(), timer.rounds_per_cycle())
    );
    println!();
    for line in clock::render_big_countdown(rem) {
        println!("  {line}");
    }
}

use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Work,
    ShortBreak,
    LongBreak,
}

impl Phase {
    pub fn label(self) -> &'static str {
        match self {
            Phase::Work => "focus",
            Phase::ShortBreak => "short break",
            Phase::LongBreak => "long break",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimerStatus {
    Idle,
    Running,
    Paused,
    Finished,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TimerConfig {
    pub work: Duration,
    pub short_break: Duration,
    pub long_break: Duration,
    pub rounds_before_long_break: u32,
}

impl Default for TimerConfig {
    fn default() -> Self {
        Self {
            work: Duration::from_secs(25 * 60),
            short_break: Duration::from_secs(5 * 60),
            long_break: Duration::from_secs(15 * 60),
            rounds_before_long_break: 4,
        }
    }
}

impl TimerConfig {
    pub fn duration_for(&self, phase: Phase) -> Duration {
        match phase {
            Phase::Work => self.work,
            Phase::ShortBreak => self.short_break,
            Phase::LongBreak => self.long_break,
        }
    }
}

const MIN_PHASE_SECS: u64 = 60;
const MAX_PHASE_SECS: u64 = 180 * 60;

#[derive(Debug, Clone)]
pub struct PomodoroTimer {
    config: TimerConfig,
    phase: Phase,
    status: TimerStatus,
    phase_duration: Duration,
    // Accumulated time from completed running segments so pause/resume stays drift-free.
    accumulated: Duration,
    resumed_at: Option<Instant>,
    completed_work_rounds: u32,
}

impl PomodoroTimer {
    pub fn new(mut config: TimerConfig) -> Self {
        config.rounds_before_long_break = config.rounds_before_long_break.max(1);
        let phase_duration = config.duration_for(Phase::Work);
        Self {
            config,
            phase: Phase::Work,
            status: TimerStatus::Idle,
            phase_duration,
            accumulated: Duration::ZERO,
            resumed_at: None,
            completed_work_rounds: 0,
        }
    }

    pub fn phase(&self) -> Phase {
        self.phase
    }

    pub fn status(&self) -> TimerStatus {
        self.status
    }

    pub fn phase_duration(&self) -> Duration {
        self.phase_duration
    }

    pub fn completed_work_rounds(&self) -> u32 {
        self.completed_work_rounds
    }

    pub fn rounds_per_cycle(&self) -> u32 {
        self.config.rounds_before_long_break
    }

    pub fn current_cycle_completed(&self) -> u32 {
        let cycle = self.config.rounds_before_long_break;
        if self.phase == Phase::LongBreak {
            cycle
        } else {
            self.completed_work_rounds % cycle
        }
    }

    pub fn start_or_resume(&mut self, now: Instant) {
        if matches!(self.status, TimerStatus::Idle | TimerStatus::Paused) {
            self.resumed_at = Some(now);
            self.status = TimerStatus::Running;
        }
    }

    pub fn pause(&mut self, now: Instant) {
        if self.status == TimerStatus::Running {
            self.accumulated = self.elapsed(now).min(self.phase_duration);
            self.resumed_at = None;
            self.status = TimerStatus::Paused;
        }
    }

    pub fn toggle(&mut self, now: Instant) {
        match self.status {
            TimerStatus::Running => self.pause(now),
            TimerStatus::Idle | TimerStatus::Paused => self.start_or_resume(now),
            TimerStatus::Finished => {
                self.advance_phase();
                self.start_or_resume(now);
            }
        }
    }

    pub fn reset(&mut self) {
        self.phase_duration = self.config.duration_for(self.phase);
        self.accumulated = Duration::ZERO;
        self.resumed_at = None;
        self.status = TimerStatus::Idle;
    }

    /// Adjusts the active phase duration in place without resetting elapsed progress.
    pub fn adjust_duration(&mut self, delta_secs: i64, now: Instant) {
        if self.status == TimerStatus::Finished {
            return;
        }
        let elapsed_secs = self.elapsed(now).as_secs();
        let min_secs = MIN_PHASE_SECS.max(elapsed_secs + 1);
        let current = self.phase_duration.as_secs() as i64;
        let updated = (current + delta_secs).clamp(min_secs as i64, MAX_PHASE_SECS as i64) as u64;
        self.phase_duration = Duration::from_secs(updated);
    }

    /// Moves to the next phase without counting an unfinished work phase as completed.
    pub fn skip(&mut self) {
        self.phase = match self.phase {
            Phase::Work => Phase::ShortBreak,
            Phase::ShortBreak | Phase::LongBreak => Phase::Work,
        };
        self.reset();
    }

    pub fn next_phase(&self) -> Phase {
        let cycle = self.config.rounds_before_long_break;
        match self.phase {
            Phase::Work => {
                if self.completed_work_rounds > 0
                    && self.completed_work_rounds.is_multiple_of(cycle)
                {
                    Phase::LongBreak
                } else {
                    Phase::ShortBreak
                }
            }
            Phase::ShortBreak | Phase::LongBreak => Phase::Work,
        }
    }

    pub fn advance_phase(&mut self) {
        self.phase = self.next_phase();
        self.reset();
    }

    /// Updates elapsed state; returns `Some(phase)` once on the tick a phase finishes.
    pub fn tick(&mut self, now: Instant) -> Option<Phase> {
        if self.status != TimerStatus::Running {
            return None;
        }

        if self.elapsed(now) >= self.phase_duration {
            self.accumulated = self.phase_duration;
            self.resumed_at = None;
            self.status = TimerStatus::Finished;

            let finished = self.phase;
            if finished == Phase::Work {
                self.completed_work_rounds += 1;
            }
            return Some(finished);
        }

        None
    }

    pub fn elapsed(&self, now: Instant) -> Duration {
        let active = self
            .resumed_at
            .map(|start| now.saturating_duration_since(start))
            .unwrap_or(Duration::ZERO);
        (self.accumulated + active).min(self.phase_duration)
    }

    pub fn remaining(&self, now: Instant) -> Duration {
        self.phase_duration.saturating_sub(self.elapsed(now))
    }

    pub fn progress(&self, now: Instant) -> f64 {
        let total = self.phase_duration.as_secs_f64();
        if total <= 0.0 {
            return 1.0;
        }
        (self.elapsed(now).as_secs_f64() / total).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fast_config() -> TimerConfig {
        TimerConfig {
            work: Duration::from_secs(10),
            short_break: Duration::from_secs(3),
            long_break: Duration::from_secs(6),
            rounds_before_long_break: 2,
        }
    }

    #[test]
    fn starts_pauses_and_resumes_without_drift() {
        let mut timer = PomodoroTimer::new(fast_config());
        let t0 = Instant::now();

        assert_eq!(timer.status(), TimerStatus::Idle);
        assert_eq!(timer.remaining(t0), Duration::from_secs(10));

        timer.toggle(t0);
        assert_eq!(timer.status(), TimerStatus::Running);
        assert_eq!(
            timer.remaining(t0 + Duration::from_secs(4)),
            Duration::from_secs(6)
        );

        timer.toggle(t0 + Duration::from_secs(4));
        assert_eq!(timer.status(), TimerStatus::Paused);
        // Time passing while paused must not reduce remaining time.
        assert_eq!(
            timer.remaining(t0 + Duration::from_secs(100)),
            Duration::from_secs(6)
        );

        timer.toggle(t0 + Duration::from_secs(100));
        assert_eq!(timer.tick(t0 + Duration::from_secs(105)), None);
        assert_eq!(timer.tick(t0 + Duration::from_secs(106)), Some(Phase::Work));
        assert_eq!(timer.status(), TimerStatus::Finished);
        assert_eq!(timer.completed_work_rounds(), 1);
    }

    #[test]
    fn enters_long_break_after_configured_work_rounds() {
        let mut timer = PomodoroTimer::new(fast_config());
        let mut t = Instant::now();

        // Round 1 work -> short break
        timer.toggle(t);
        t += Duration::from_secs(10);
        assert_eq!(timer.tick(t), Some(Phase::Work));
        timer.advance_phase();
        assert_eq!(timer.phase(), Phase::ShortBreak);
        assert_eq!(timer.current_cycle_completed(), 1);

        // Short break -> round 2 work
        timer.toggle(t);
        t += Duration::from_secs(3);
        assert_eq!(timer.tick(t), Some(Phase::ShortBreak));
        timer.advance_phase();
        assert_eq!(timer.phase(), Phase::Work);

        // Round 2 work -> long break
        timer.toggle(t);
        t += Duration::from_secs(10);
        assert_eq!(timer.tick(t), Some(Phase::Work));
        timer.advance_phase();
        assert_eq!(timer.phase(), Phase::LongBreak);
        assert_eq!(timer.current_cycle_completed(), 2);

        // Long break -> fresh cycle work
        timer.advance_phase();
        assert_eq!(timer.phase(), Phase::Work);
        assert_eq!(timer.current_cycle_completed(), 0);
    }

    #[test]
    fn skip_does_not_increment_completed_work_rounds() {
        let mut timer = PomodoroTimer::new(fast_config());
        let t0 = Instant::now();

        timer.toggle(t0);
        timer.skip();
        assert_eq!(timer.phase(), Phase::ShortBreak);
        assert_eq!(timer.status(), TimerStatus::Idle);
        assert_eq!(timer.completed_work_rounds(), 0);

        timer.skip();
        assert_eq!(timer.phase(), Phase::Work);
    }

    #[test]
    fn reset_restores_elapsed_and_progress() {
        let mut timer = PomodoroTimer::new(fast_config());
        let t0 = Instant::now();

        timer.toggle(t0);
        assert!((timer.progress(t0 + Duration::from_secs(5)) - 0.5).abs() < 0.01);

        timer.reset();
        assert_eq!(timer.status(), TimerStatus::Idle);
        assert_eq!(
            timer.remaining(t0 + Duration::from_secs(5)),
            Duration::from_secs(10)
        );
        assert_eq!(timer.progress(t0 + Duration::from_secs(5)), 0.0);
    }

    #[test]
    fn nudges_duration_within_bounds_without_ending_active_run() {
        let mut timer = PomodoroTimer::new(TimerConfig::default());
        let t0 = Instant::now();

        timer.adjust_duration(60, t0);
        assert_eq!(timer.remaining(t0), Duration::from_secs(26 * 60));

        // Lower bound clamps at 1 minute while idle.
        timer.adjust_duration(-60 * 60, t0);
        assert_eq!(timer.remaining(t0), Duration::from_secs(60));

        // While running past 90s, nudging down must keep at least 1s remaining.
        timer.reset();
        timer.toggle(t0);
        let later = t0 + Duration::from_secs(90);
        timer.adjust_duration(-60 * 60, later);
        assert_eq!(timer.remaining(later), Duration::from_secs(1));
        assert_eq!(timer.status(), TimerStatus::Running);
    }
}

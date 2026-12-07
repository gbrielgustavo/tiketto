use std::time::{Duration, Instant};

use crate::config::AppConfig;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TimerMode {
    Focus = 0,
    ShortBreak = 1,
    LongBreak = 2,
}

impl TimerMode {
    pub fn from_u8(v: u8) -> Self {
        match v {
            1 => TimerMode::ShortBreak,
            2 => TimerMode::LongBreak,
            _ => TimerMode::Focus,
        }
    }

    pub fn is_break(self) -> bool {
        matches!(self, TimerMode::ShortBreak | TimerMode::LongBreak)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum TimerStatus {
    Idle = 0,
    Running = 1,
    Paused = 2,
    WaitingNext = 3,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TimerTickResult {
    pub second_changed: bool,
    pub is_even_second: bool,
    pub period_completed: Option<TimerMode>,
}

pub struct TimerEngine {
    pub mode: TimerMode,
    pub status: TimerStatus,
    pub completed_focus_cycles: u32,
    total_duration: Duration,
    remaining: Duration,
    last_update: Option<Instant>,
    last_whole_secs: u64,
}

impl TimerEngine {
    pub fn new(config: &AppConfig) -> Self {
        let total = Duration::from_secs(u64::from(config.focus_minutes.max(1)) * 60);
        Self {
            mode: TimerMode::Focus,
            status: TimerStatus::Idle,
            completed_focus_cycles: 0,
            total_duration: total,
            remaining: total,
            last_update: None,
            last_whole_secs: total.as_secs(),
        }
    }

    pub fn duration_for(mode: TimerMode, config: &AppConfig) -> Duration {
        let mins = match mode {
            TimerMode::Focus => config.focus_minutes,
            TimerMode::ShortBreak => config.short_break_minutes,
            TimerMode::LongBreak => config.long_break_minutes,
        };
        Duration::from_secs(u64::from(mins.max(1)) * 60)
    }

    pub fn start_or_resume(&mut self, now: Instant) {
        if self.status != TimerStatus::Running {
            self.status = TimerStatus::Running;
            self.last_update = Some(now);
            self.last_whole_secs = self.remaining_whole_secs();
        }
    }

    pub fn pause(&mut self) {
        if self.status == TimerStatus::Running {
            self.status = TimerStatus::Paused;
            self.last_update = None;
        }
    }

    pub fn toggle_run_pause(&mut self, now: Instant) {
        match self.status {
            TimerStatus::Running => self.pause(),
            TimerStatus::Idle | TimerStatus::Paused | TimerStatus::WaitingNext => {
                self.start_or_resume(now)
            }
        }
    }

    pub fn reset_current(&mut self, config: &AppConfig) {
        let dur = Self::duration_for(self.mode, config);
        self.total_duration = dur;
        self.remaining = dur;
        self.status = TimerStatus::Idle;
        self.last_update = None;
        self.last_whole_secs = dur.as_secs();
    }

    /// 1st click (when running/paused/waiting) resets the current period;
    /// 2nd click (when already Idle) resets completed cycles and returns to Focus.
    pub fn reset_or_clear_cycles(&mut self, config: &AppConfig) {
        if self.status == TimerStatus::Idle {
            self.completed_focus_cycles = 0;
            self.mode = TimerMode::Focus;
        }
        self.reset_current(config);
    }

    pub fn select_mode(&mut self, mode: TimerMode, config: &AppConfig) {
        self.mode = mode;
        self.reset_current(config);
    }

    /// Updates duration if the active mode's configured duration changed (restarts current period).
    pub fn apply_config_durations(&mut self, config: &AppConfig) {
        let new_dur = Self::duration_for(self.mode, config);
        if new_dur != self.total_duration {
            self.reset_current(config);
        }
    }

    pub fn total_duration_secs(&self) -> u64 {
        self.total_duration.as_secs()
    }

    pub fn elapsed_ms(&self) -> u64 {
        self.total_duration
            .saturating_sub(self.remaining)
            .as_millis() as u64
    }

    pub fn skip_period(&mut self, config: &AppConfig, now: Instant) {
        let finished_focus = self.mode == TimerMode::Focus && config.count_skipped_focus;
        if finished_focus {
            self.completed_focus_cycles += 1;
        }
        let next = self.next_mode_after(self.mode, config, finished_focus);
        self.transition_to(next, config, true, now);
    }

    pub fn update(&mut self, now: Instant, config: &AppConfig) -> TimerTickResult {
        if self.status != TimerStatus::Running {
            return TimerTickResult::default();
        }

        let elapsed = match self.last_update {
            Some(prev) => now.saturating_duration_since(prev),
            None => Duration::ZERO,
        };
        self.last_update = Some(now);

        if elapsed >= self.remaining {
            let finished_mode = self.mode;
            if finished_mode == TimerMode::Focus {
                self.completed_focus_cycles += 1;
            }
            let next = self.next_mode_after(finished_mode, config, true);
            let auto_start = if next.is_break() {
                config.auto_start_breaks
            } else {
                config.auto_start_focus
            };
            self.transition_to(next, config, auto_start, now);

            return TimerTickResult {
                second_changed: false,
                is_even_second: false,
                period_completed: Some(finished_mode),
            };
        }

        self.remaining -= elapsed;
        let current_whole = self.remaining_whole_secs();
        let second_changed = current_whole != self.last_whole_secs;
        self.last_whole_secs = current_whole;

        TimerTickResult {
            second_changed,
            is_even_second: current_whole % 2 == 0,
            period_completed: None,
        }
    }

    fn next_mode_after(
        &self,
        finished: TimerMode,
        config: &AppConfig,
        just_completed_focus: bool,
    ) -> TimerMode {
        match finished {
            TimerMode::Focus => {
                let interval = config.cycles_before_long_break.max(1);
                if just_completed_focus
                    && self.completed_focus_cycles > 0
                    && self.completed_focus_cycles % interval == 0
                {
                    TimerMode::LongBreak
                } else {
                    TimerMode::ShortBreak
                }
            }
            TimerMode::ShortBreak | TimerMode::LongBreak => TimerMode::Focus,
        }
    }

    fn transition_to(
        &mut self,
        next_mode: TimerMode,
        config: &AppConfig,
        auto_start: bool,
        now: Instant,
    ) {
        self.mode = next_mode;
        let dur = Self::duration_for(next_mode, config);
        self.total_duration = dur;
        self.remaining = dur;
        self.last_whole_secs = dur.as_secs();

        if auto_start {
            self.status = TimerStatus::Running;
            self.last_update = Some(now);
        } else {
            self.status = TimerStatus::WaitingNext;
            self.last_update = None;
        }
    }

    pub fn remaining_whole_secs(&self) -> u64 {
        let secs = self.remaining.as_secs();
        if self.remaining.subsec_nanos() > 0 {
            secs + 1
        } else {
            secs
        }
    }

    pub fn ms_until_next_second(&self) -> u64 {
        let sub_ms = self.remaining.subsec_millis() as u64;
        if sub_ms == 0 { 1000 } else { sub_ms + 5 }
    }

    pub fn remaining_formatted(&self) -> String {
        let total_secs = self.remaining_whole_secs();
        let mins = total_secs / 60;
        let secs = total_secs % 60;
        format!("{mins:02}:{secs:02}")
    }

    pub fn remaining_fraction(&self) -> f32 {
        let total = self.total_duration.as_secs_f32();
        if total <= 0.0 {
            return 0.0;
        }
        (self.remaining.as_secs_f32() / total).clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_config() -> AppConfig {
        AppConfig {
            focus_minutes: 1,
            short_break_minutes: 1,
            long_break_minutes: 2,
            cycles_before_long_break: 2,
            auto_start_breaks: false,
            auto_start_focus: true,
            ..Default::default()
        }
    }

    #[test]
    fn test_tick_and_completion_cycles() {
        let cfg = test_config();
        let start = Instant::now();
        let mut engine = TimerEngine::new(&cfg);

        assert_eq!(engine.remaining_formatted(), "01:00");
        engine.start_or_resume(start);

        let tick1 = engine.update(start + Duration::from_secs(1), &cfg);
        assert!(tick1.second_changed);
        assert_eq!(engine.remaining_formatted(), "00:59");

        let done1 = engine.update(start + Duration::from_secs(60), &cfg);
        assert_eq!(done1.period_completed, Some(TimerMode::Focus));
        assert_eq!(engine.completed_focus_cycles, 1);
        assert_eq!(engine.mode, TimerMode::ShortBreak);
        assert_eq!(engine.status, TimerStatus::WaitingNext);

        let t2 = start + Duration::from_secs(65);
        engine.start_or_resume(t2);
        let done2 = engine.update(t2 + Duration::from_secs(60), &cfg);
        assert_eq!(done2.period_completed, Some(TimerMode::ShortBreak));
        assert_eq!(engine.mode, TimerMode::Focus);
        assert_eq!(engine.status, TimerStatus::Running);

        let done3 = engine.update(t2 + Duration::from_secs(120), &cfg);
        assert_eq!(done3.period_completed, Some(TimerMode::Focus));
        assert_eq!(engine.completed_focus_cycles, 2);
        assert_eq!(engine.mode, TimerMode::LongBreak);
    }
}

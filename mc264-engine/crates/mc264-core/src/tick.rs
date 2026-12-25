pub const DEFAULT_TICK_RATE: f32 = 20.0;
pub const DEFAULT_NANOSECONDS_PER_TICK: u64 = 50_000_000;

#[derive(Debug, Clone)]
pub struct TickRateManager {
    tick_rate: f32,
    nanoseconds_per_tick: u64,
    frozen: bool,
    frozen_ticks_to_run: u32,
    tick_count: u64,
}

impl Default for TickRateManager {
    fn default() -> Self {
        Self::new()
    }
}

impl TickRateManager {
    pub fn new() -> Self {
        Self {
            tick_rate: DEFAULT_TICK_RATE,
            nanoseconds_per_tick: DEFAULT_NANOSECONDS_PER_TICK,
            frozen: false,
            frozen_ticks_to_run: 0,
            tick_count: 0,
        }
    }

    pub fn set_tick_rate(&mut self, rate: f32) {
        let clamped = rate.max(1.0);
        self.tick_rate = clamped;
        self.nanoseconds_per_tick = (1_000_000_000.0 / clamped as f64).round() as u64;
    }

    pub fn tick_rate(&self) -> f32 {
        self.tick_rate
    }

    pub fn nanoseconds_per_tick(&self) -> u64 {
        self.nanoseconds_per_tick
    }

    pub fn set_frozen(&mut self, frozen: bool) {
        self.frozen = frozen;
        if !frozen {
            self.frozen_ticks_to_run = 0;
        }
    }

    pub fn is_frozen(&self) -> bool {
        self.frozen
    }

    pub fn step_frozen_ticks(&mut self, ticks: u32) {
        if self.frozen {
            self.frozen_ticks_to_run = self.frozen_ticks_to_run.saturating_add(ticks);
        }
    }

    pub fn runs_normally(&self) -> bool {
        !self.frozen || self.frozen_ticks_to_run > 0
    }

    pub fn tick(&mut self) -> bool {
        if !self.frozen {
            self.tick_count += 1;
            true
        } else if self.frozen_ticks_to_run > 0 {
            self.frozen_ticks_to_run -= 1;
            self.tick_count += 1;
            true
        } else {
            false
        }
    }

    pub fn tick_count(&self) -> u64 {
        self.tick_count
    }
}

use city_sim_core::{RenderSnapshot, SimulationEngine, World};
use std::time::{Duration, Instant};

pub const SIM_STEP_SECONDS: f32 = 0.75;

pub struct CityRuntime {
    engine: SimulationEngine,
    pub paused: bool,
    last_update: Instant,
    accumulator: Duration,
}

impl CityRuntime {
    pub fn new() -> Self {
        Self {
            engine: SimulationEngine::new(World::tiny_commute_city()),
            paused: false,
            last_update: Instant::now(),
            accumulator: Duration::ZERO,
        }
    }

    pub fn update(&mut self) {
        let now = Instant::now();
        let delta = now.saturating_duration_since(self.last_update);
        self.last_update = now;

        if self.paused {
            return;
        }

        self.accumulator += delta;
        let step = Duration::from_secs_f32(SIM_STEP_SECONDS);
        while self.accumulator >= step {
            self.engine.tick();
            self.accumulator -= step;
        }
    }

    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
        self.last_update = Instant::now();
    }

    pub fn render_snapshot(&self) -> RenderSnapshot {
        self.engine.render_snapshot()
    }
}

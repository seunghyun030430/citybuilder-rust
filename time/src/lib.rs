pub type Tick = u64;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Time {
    current_tick: Tick,
}

impl Time {
    pub fn new() -> Self {
        Self { current_tick: 0 }
    }

    pub fn current_tick(&self) -> Tick {
        self.current_tick
    }

    pub fn set_current_tick(&mut self, tick: Tick) {
        self.current_tick = tick;
    }

    pub fn advance_tick(&mut self) -> Tick {
        let tick = self.current_tick;
        self.current_tick += 1;
        tick
    }
}

impl Default for Time {
    fn default() -> Self {
        Self::new()
    }
}

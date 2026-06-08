use crate::world::World;
use time::Tick;

#[derive(Debug, Copy, Clone)]
pub struct TrafficSummary {
    pub observed_at: Tick,
    pub average_speed_mps: f32,
}

#[derive(Debug, Copy, Clone)]
pub struct Observation {
    pub traffic: TrafficSummary,
}

pub struct Observer;

impl Observer {
    pub fn observe(world: &World, tick: Tick) -> Observation {
        let commuters = world
            .persons
            .iter()
            .filter(|person| matches!(person.location, crate::world::Location::OnTrip { .. }))
            .count();
        let average_speed_mps = if commuters > 10 { 7.0 } else { 13.0 };

        Observation {
            traffic: TrafficSummary {
                observed_at: tick,
                average_speed_mps,
            },
        }
    }
}

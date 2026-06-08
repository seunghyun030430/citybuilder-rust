use crate::observer::Observation;
use crate::packets::{ApplicationQuery, ApplicationResponse, NavigationPacket};
use crate::world::World;
use packet::{Packet, PacketSystem, Priority};
use time::Tick;

pub struct ApplicationContext<'a> {
    pub world: &'a World,
    pub observation: &'a Observation,
}

pub enum ApplicationSystem {
    Navigation(NavigationSystem),
}

impl ApplicationSystem {
    pub fn navigation() -> Self {
        Self::Navigation(NavigationSystem::new())
    }
}

impl<'a> PacketSystem<ApplicationContext<'a>, ApplicationQuery, ApplicationResponse>
    for ApplicationSystem
{
    fn process(
        &mut self,
        tick: Tick,
        context: &ApplicationContext<'a>,
        query: &Packet<ApplicationQuery>,
    ) -> Option<Packet<ApplicationResponse>> {
        match self {
            ApplicationSystem::Navigation(system) => system.process(tick, context, query),
        }
    }
}

pub struct NavigationSystem {
    navigation_latency_ticks: Tick,
}

impl NavigationSystem {
    pub fn new() -> Self {
        Self {
            navigation_latency_ticks: 1,
        }
    }
}

impl<'a> PacketSystem<ApplicationContext<'a>, ApplicationQuery, ApplicationResponse>
    for NavigationSystem
{
    fn process(
        &mut self,
        tick: Tick,
        context: &ApplicationContext<'a>,
        query: &Packet<ApplicationQuery>,
    ) -> Option<Packet<ApplicationResponse>> {
        let ApplicationQuery::Navigation(nav) = query.payload;

        let meters = context
            .world
            .road_distance_between_places(nav.origin, nav.destination)
            .unwrap_or_else(|| {
                let origin = context.world.place(nav.origin);
                let destination = context.world.place(nav.destination);
                let cell_distance = origin.traffic_cell.abs_diff(destination.traffic_cell) as f32;
                500.0 + cell_distance * 120.0
            });
        let estimated_seconds =
            (meters / context.observation.traffic.average_speed_mps).round() as u32;

        Some(Packet::new(
            tick,
            tick + self.navigation_latency_ticks,
            Priority::Normal,
            ApplicationResponse::Navigation(NavigationPacket {
                requester: nav.requester,
                origin: nav.origin,
                destination: nav.destination,
                estimated_seconds,
                confidence_percent: 82,
                source_observed_at: context.observation.traffic.observed_at,
            }),
        ))
    }
}

impl Default for NavigationSystem {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::observer::Observer;
    use crate::packets::NavigationQuery;
    use crate::world::World;

    #[test]
    fn navigation_system_handles_navigation_queries() {
        let world = World::tiny_commute_city();
        let observation = Observer::observe(&world, 10);
        let context = ApplicationContext {
            world: &world,
            observation: &observation,
        };
        let mut system = NavigationSystem::new();
        let query = Packet::new(
            10,
            10,
            Priority::Normal,
            ApplicationQuery::Navigation(NavigationQuery {
                requester: world.persons[0].id,
                origin: world.persons[0].home,
                destination: world.persons[0].work,
            }),
        );

        let response = system.process(10, &context, &query).expect("response");

        match response.payload {
            ApplicationResponse::Navigation(nav) => {
                assert_eq!(nav.requester, world.persons[0].id);
                assert_eq!(nav.source_observed_at, 10);
            }
        }
    }
}

use crate::observer::Observation;
use crate::packets::{NavigationPacket, SimulationPacket};
use crate::world::{MapPosition, PlaceId, RoadNodeId, World};
use packet::{Packet, PacketHandler, Priority};
use time::Tick;

pub struct SimulationPacketContext<'a> {
    pub world: &'a mut World,
    pub observation: &'a Observation,
}

pub enum SimulationPacketHandler {
    Navigation(NavigationSystem),
    ApplicationMailbox(ApplicationMailboxSystem),
}

impl SimulationPacketHandler {
    pub fn navigation(world: &World) -> Self {
        Self::Navigation(NavigationSystem::from_world(world))
    }

    pub fn application_mailbox() -> Self {
        Self::ApplicationMailbox(ApplicationMailboxSystem)
    }
}

impl<'a> PacketHandler<SimulationPacketContext<'a>, SimulationPacket> for SimulationPacketHandler {
    fn handle(
        &mut self,
        tick: Tick,
        context: &mut SimulationPacketContext<'a>,
        packet: &Packet<SimulationPacket>,
    ) -> Option<Vec<Packet<SimulationPacket>>> {
        match self {
            SimulationPacketHandler::Navigation(system) => system.handle(tick, context, packet),
            SimulationPacketHandler::ApplicationMailbox(system) => {
                system.handle(tick, context, packet)
            }
        }
    }
}

pub struct NavigationSystem {
    navigation_latency_ticks: Tick,
    map: NavigationMap,
}

impl NavigationSystem {
    pub fn from_world(world: &World) -> Self {
        Self {
            navigation_latency_ticks: 1,
            map: NavigationMap::from_world(world),
        }
    }
}

impl<'a> PacketHandler<SimulationPacketContext<'a>, SimulationPacket> for NavigationSystem {
    fn handle(
        &mut self,
        tick: Tick,
        context: &mut SimulationPacketContext<'a>,
        packet: &Packet<SimulationPacket>,
    ) -> Option<Vec<Packet<SimulationPacket>>> {
        let SimulationPacket::NavigationQuery(nav) = packet.payload else {
            return None;
        };

        let meters = self
            .map
            .distance_between_places(nav.origin, nav.destination)
            .unwrap_or(500.0);
        let estimated_seconds =
            (meters / context.observation.traffic.average_speed_mps).round() as u32;

        Some(vec![Packet::new(
            tick,
            tick + self.navigation_latency_ticks,
            Priority::Normal,
            SimulationPacket::NavigationPacket(NavigationPacket {
                requester: nav.requester,
                origin: nav.origin,
                destination: nav.destination,
                estimated_seconds,
                confidence_percent: 82,
                source_observed_at: context.observation.traffic.observed_at,
            }),
        )])
    }
}

impl Default for NavigationSystem {
    fn default() -> Self {
        Self {
            navigation_latency_ticks: 1,
            map: NavigationMap::empty(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct NavigationMap {
    places: Vec<NavigationPlace>,
    nodes: Vec<NavigationNode>,
    edges: Vec<NavigationEdge>,
}

impl NavigationMap {
    pub fn empty() -> Self {
        Self {
            places: Vec::new(),
            nodes: Vec::new(),
            edges: Vec::new(),
        }
    }

    pub fn from_world(world: &World) -> Self {
        Self {
            places: world
                .places
                .iter()
                .map(|place| NavigationPlace {
                    id: place.id,
                    road_node: place.road_node,
                    position: world.place_position(place.id),
                })
                .collect(),
            nodes: world
                .road_nodes
                .iter()
                .map(|node| NavigationNode {
                    id: node.id,
                    position: node.position,
                })
                .collect(),
            edges: world
                .road_edges
                .iter()
                .map(|edge| NavigationEdge {
                    from: edge.from,
                    to: edge.to,
                    length: world
                        .road_edge_path(edge, edge.from)
                        .windows(2)
                        .map(|segment| segment[0].distance_to(segment[1]))
                        .sum(),
                })
                .collect(),
        }
    }

    pub fn distance_between_places(&self, from: PlaceId, to: PlaceId) -> Option<f32> {
        let origin = self.place(from)?;
        let destination = self.place(to)?;
        let road_distance = self.distance_between_nodes(origin.road_node, destination.road_node)?;
        Some(
            origin
                .position
                .distance_to(self.node(origin.road_node)?.position)
                + road_distance
                + self
                    .node(destination.road_node)?
                    .position
                    .distance_to(destination.position),
        )
    }

    fn distance_between_nodes(&self, from: RoadNodeId, to: RoadNodeId) -> Option<f32> {
        if from == to {
            return Some(0.0);
        }

        let mut distances = vec![f32::INFINITY; self.nodes.len()];
        let mut visited = vec![false; self.nodes.len()];
        distances[from.0] = 0.0;

        for _ in 0..self.nodes.len() {
            let current_index = (0..self.nodes.len())
                .filter(|index| !visited[*index])
                .min_by(|a, b| distances[*a].total_cmp(&distances[*b]))?;

            if !distances[current_index].is_finite() {
                return None;
            }
            if current_index == to.0 {
                return Some(distances[current_index]);
            }

            visited[current_index] = true;
            let current = RoadNodeId(current_index);
            for edge in self.edges.iter().filter(|edge| edge.touches(current)) {
                let next = edge.other(current);
                let candidate = distances[current_index] + edge.length;
                if candidate < distances[next.0] {
                    distances[next.0] = candidate;
                }
            }
        }

        None
    }

    fn place(&self, id: PlaceId) -> Option<&NavigationPlace> {
        self.places.iter().find(|place| place.id == id)
    }

    fn node(&self, id: RoadNodeId) -> Option<&NavigationNode> {
        self.nodes.get(id.0).filter(|node| node.id == id)
    }
}

#[derive(Debug, Copy, Clone)]
struct NavigationPlace {
    id: PlaceId,
    road_node: RoadNodeId,
    position: MapPosition,
}

#[derive(Debug, Copy, Clone)]
struct NavigationNode {
    id: RoadNodeId,
    position: MapPosition,
}

#[derive(Debug, Copy, Clone)]
struct NavigationEdge {
    from: RoadNodeId,
    to: RoadNodeId,
    length: f32,
}

impl NavigationEdge {
    fn touches(self, node: RoadNodeId) -> bool {
        self.from == node || self.to == node
    }

    fn other(self, node: RoadNodeId) -> RoadNodeId {
        if self.from == node {
            self.to
        } else {
            self.from
        }
    }
}

pub struct ApplicationMailboxSystem;

impl<'a> PacketHandler<SimulationPacketContext<'a>, SimulationPacket> for ApplicationMailboxSystem {
    fn handle(
        &mut self,
        _tick: Tick,
        context: &mut SimulationPacketContext<'a>,
        packet: &Packet<SimulationPacket>,
    ) -> Option<Vec<Packet<SimulationPacket>>> {
        let SimulationPacket::NavigationPacket(nav) = packet.payload else {
            return None;
        };

        let person = context.world.person_mut(nav.requester);
        person.applications.navigation.push(nav);
        Some(Vec::new())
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
        let mut world = World::tiny_commute_city();
        let observation = Observer::observe(&world, 10);
        let mut context = SimulationPacketContext {
            world: &mut world,
            observation: &observation,
        };
        let mut system = NavigationSystem::from_world(context.world);
        let query = Packet::new(
            10,
            10,
            Priority::Normal,
            SimulationPacket::NavigationQuery(NavigationQuery {
                requester: context.world.persons[0].id,
                origin: context.world.persons[0].home,
                destination: context.world.persons[0].work,
            }),
        );

        let emitted = system.handle(10, &mut context, &query).expect("response");

        match emitted[0].payload {
            SimulationPacket::NavigationPacket(nav) => {
                assert_eq!(nav.requester, context.world.persons[0].id);
                assert_eq!(nav.source_observed_at, 10);
            }
            _ => panic!("expected navigation packet"),
        }
    }

    #[test]
    fn navigation_app_uses_its_own_grid_network_snapshot() {
        let world = World::tiny_commute_city();
        let map = NavigationMap::from_world(&world);

        let distance = map
            .distance_between_places(world.persons[0].home, world.persons[0].work)
            .expect("route");

        assert!(distance > 1_300.0);
        assert!(distance < 1_600.0);
    }

    #[test]
    fn application_mailbox_handler_delivers_navigation_packets() {
        let mut world = World::tiny_commute_city();
        let observation = Observer::observe(&world, 10);
        let person = world.persons[0].id;
        let mut context = SimulationPacketContext {
            world: &mut world,
            observation: &observation,
        };
        let mut system = ApplicationMailboxSystem;
        let packet = Packet::new(
            10,
            10,
            Priority::Normal,
            SimulationPacket::NavigationPacket(NavigationPacket {
                requester: person,
                origin: context.world.persons[0].home,
                destination: context.world.persons[0].work,
                estimated_seconds: 40,
                confidence_percent: 80,
                source_observed_at: 10,
            }),
        );

        system
            .handle(10, &mut context, &packet)
            .expect("packet handled");

        assert_eq!(
            context.world.persons[0].applications.navigation[0].estimated_seconds,
            40
        );
    }
}

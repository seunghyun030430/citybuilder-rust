use crate::packets::NavigationPacket;
use crate::world::{
    Location, MapPosition, Person, PersonId, PersonIntent, PlaceId, PlaceKind, RoadEdge,
    RoadEdgeId, RoadKind, RoadNode, RoadNodeId, World,
};
use crate::world::{Player, PlayerId};
use time::Tick;

#[derive(Debug, Clone)]
pub struct RenderSnapshot {
    pub tick: Tick,
    pub places: Vec<RenderPlace>,
    pub road_nodes: Vec<RenderRoadNode>,
    pub road_edges: Vec<RenderRoadEdge>,
    pub persons: Vec<RenderPerson>,
    pub players: Vec<RenderPlayer>,
    pub queues: RenderQueues,
    pub last_event: Option<RenderEvent>,
}

impl RenderSnapshot {
    pub fn from_world(
        world: &World,
        tick: Tick,
        pending_queries: usize,
        pending_responses: usize,
    ) -> Self {
        Self {
            tick,
            places: world
                .places
                .iter()
                .map(|place| RenderPlace::from_world(world, place))
                .collect(),
            road_nodes: world.road_nodes.iter().map(RenderRoadNode::from).collect(),
            road_edges: world
                .road_edges
                .iter()
                .map(|edge| RenderRoadEdge::from_world(world, edge))
                .collect(),
            persons: world
                .persons
                .iter()
                .map(|person| RenderPerson::from_world(world, person))
                .collect(),
            players: world.players.iter().map(RenderPlayer::from).collect(),
            queues: RenderQueues {
                pending_queries,
                pending_responses,
            },
            last_event: world.events.last().map(RenderEvent::from),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum RenderId {
    Person(PersonId),
    Place(PlaceId),
    RoadNode(RoadNodeId),
    RoadSegment(RoadEdgeId, usize),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct RenderPoint {
    pub x: i32,
    pub z: i32,
}

impl From<MapPosition> for RenderPoint {
    fn from(position: MapPosition) -> Self {
        Self {
            x: position.x,
            z: position.z,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RenderPlace {
    pub id: RenderId,
    pub place_id: PlaceId,
    pub name: String,
    pub kind: RenderPlaceKind,
    pub traffic_cell: u16,
    pub road_node: RoadNodeId,
    pub position: RenderPoint,
}

impl RenderPlace {
    fn from_world(world: &World, place: &crate::world::Place) -> Self {
        Self {
            id: RenderId::Place(place.id),
            place_id: place.id,
            name: place.name.clone(),
            kind: place.kind.into(),
            traffic_cell: place.traffic_cell,
            road_node: place.road_node,
            position: world.place_position(place.id).into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct RenderPlayer {
    pub player_id: PlayerId,
    pub name: String,
    pub navigation_responses: Vec<NavigationPacket>,
}

impl From<&Player> for RenderPlayer {
    fn from(player: &Player) -> Self {
        Self {
            player_id: player.id,
            name: player.name.clone(),
            navigation_responses: player.applications.navigation.responses.clone(),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum RenderPlaceKind {
    Home,
    Work,
}

impl From<PlaceKind> for RenderPlaceKind {
    fn from(kind: PlaceKind) -> Self {
        match kind {
            PlaceKind::Home => Self::Home,
            PlaceKind::Work => Self::Work,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RenderRoadNode {
    pub id: RenderId,
    pub node_id: RoadNodeId,
    pub name: String,
    pub position: RenderPoint,
    pub has_signal: bool,
}

impl From<&RoadNode> for RenderRoadNode {
    fn from(node: &RoadNode) -> Self {
        Self {
            id: RenderId::RoadNode(node.id),
            node_id: node.id,
            name: node.name.clone(),
            position: node.position.into(),
            has_signal: node.has_signal,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RenderRoadEdge {
    pub edge_id: RoadEdgeId,
    pub name: String,
    pub from: RoadNodeId,
    pub to: RoadNodeId,
    pub path: Vec<RenderPoint>,
    pub kind: RenderRoadKind,
    pub lanes_per_direction: u8,
    pub speed_limit_kph: u16,
    pub has_sidewalks: bool,
    pub road_width_m: f32,
    pub carriageway_width_m: f32,
}

impl RenderRoadEdge {
    fn from_world(world: &World, edge: &RoadEdge) -> Self {
        let path = world
            .road_edge_path(edge, edge.from)
            .into_iter()
            .map(RenderPoint::from)
            .collect();
        Self {
            edge_id: edge.id,
            name: edge.name.clone(),
            from: edge.from,
            to: edge.to,
            path,
            kind: edge.kind.into(),
            lanes_per_direction: edge
                .vehicle_lane_profile()
                .map(|profile| profile.lanes_per_direction)
                .unwrap_or(1),
            speed_limit_kph: edge
                .vehicle_lane_profile()
                .map(|profile| profile.speed_limit_kph)
                .unwrap_or(1),
            has_sidewalks: edge.has_sidewalks,
            road_width_m: road_width_m(edge),
            carriageway_width_m: carriageway_width_m(edge),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum RenderRoadKind {
    Street,
    Curved,
    Roundabout,
}

impl From<RoadKind> for RenderRoadKind {
    fn from(kind: RoadKind) -> Self {
        match kind {
            RoadKind::Street => Self::Street,
            RoadKind::Curved => Self::Curved,
            RoadKind::Roundabout => Self::Roundabout,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RenderPerson {
    pub id: RenderId,
    pub person_id: PersonId,
    pub name: String,
    pub home: PlaceId,
    pub work: PlaceId,
    pub location: RenderLocation,
    pub intent: RenderIntent,
}

impl RenderPerson {
    fn from_world(world: &World, person: &Person) -> Self {
        Self {
            id: RenderId::Person(person.id),
            person_id: person.id,
            name: person.name.clone(),
            home: person.home,
            work: person.work,
            location: RenderLocation::from_world(world, person.location),
            intent: (&person.intent).into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderLocation {
    AtPlace(PlaceId),
    OnTrip {
        from: PlaceId,
        to: PlaceId,
        started_at: Tick,
        eta_seconds: u32,
        path: Vec<RenderPoint>,
    },
}

impl RenderLocation {
    fn from_world(world: &World, location: Location) -> Self {
        match location {
            Location::AtPlace(place) => Self::AtPlace(place),
            Location::OnTrip {
                from,
                to,
                started_at,
                eta_seconds,
            } => Self::OnTrip {
                from,
                to,
                started_at,
                eta_seconds,
                path: world
                    .road_path_between_places(from, to)
                    .into_iter()
                    .map(RenderPoint::from)
                    .collect(),
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderIntent {
    Idle,
    WaitingForNavigation {
        destination: PlaceId,
    },
    Commuting {
        destination: PlaceId,
        eta_seconds: u32,
    },
}

impl From<&PersonIntent> for RenderIntent {
    fn from(intent: &PersonIntent) -> Self {
        match *intent {
            PersonIntent::Idle => Self::Idle,
            PersonIntent::WaitingForNavigation { destination } => {
                Self::WaitingForNavigation { destination }
            }
            PersonIntent::Commuting {
                destination,
                eta_seconds,
            } => Self::Commuting {
                destination,
                eta_seconds,
            },
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct RenderQueues {
    pub pending_queries: usize,
    pub pending_responses: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderEvent {
    pub tick: Tick,
    pub text: String,
}

impl From<&crate::world::Event> for RenderEvent {
    fn from(event: &crate::world::Event) -> Self {
        Self {
            tick: event.tick,
            text: event.text.clone(),
        }
    }
}

fn road_width_m(edge: &RoadEdge) -> f32 {
    carriageway_width_m(edge) + if edge.has_sidewalks { 8.0 } else { 0.0 }
}

fn carriageway_width_m(edge: &RoadEdge) -> f32 {
    let lane_count = u32::from(
        edge.vehicle_lane_profile()
            .map(|profile| profile.lanes_per_direction)
            .unwrap_or(1)
            .max(1),
    ) * 2;
    lane_count as f32 * 3.2
}

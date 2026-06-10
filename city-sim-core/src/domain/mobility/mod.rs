use crate::domain::land_use::PlaceId;
use time::Tick;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct RoadNodeId(pub usize);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct RoadEdgeId(pub usize);

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum EdgeTravelDirection {
    Forward,
    Backward,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum LaneTurn {
    Left,
    Straight,
    Right,
    UTurn,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LaneTurnRule {
    pub direction: EdgeTravelDirection,
    pub lane_index: u8,
    pub turns: Vec<LaneTurn>,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum MovementMode {
    Vehicle,
    Pedestrian,
    Rail,
    Water,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovementGraph {
    pub mode: MovementMode,
    pub edges: Vec<MovementEdge>,
}

impl MovementGraph {
    pub fn vehicle_lanes(
        from: MovementEndpoint,
        to: MovementEndpoint,
        lanes_per_direction: u8,
        speed_limit_kph: u16,
    ) -> Self {
        Self {
            mode: MovementMode::Vehicle,
            edges: vec![MovementEdge::vehicle_lanes(
                from,
                to,
                lanes_per_direction,
                speed_limit_kph,
            )],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MovementEdge {
    pub from: MovementEndpoint,
    pub to: MovementEndpoint,
    pub profile: MovementEdgeProfile,
}

impl MovementEdge {
    pub fn vehicle_lanes(
        from: MovementEndpoint,
        to: MovementEndpoint,
        lanes_per_direction: u8,
        speed_limit_kph: u16,
    ) -> Self {
        Self {
            from,
            to,
            profile: MovementEdgeProfile::VehicleLane(VehicleLaneProfile {
                lanes_per_direction,
                lane_turns: Vec::new(),
                allow_uturn: false,
                speed_limit_kph,
            }),
        }
    }

    pub fn touches(&self, endpoint: MovementEndpoint) -> bool {
        self.from == endpoint || self.to == endpoint
    }

    pub fn other(&self, endpoint: MovementEndpoint) -> MovementEndpoint {
        if self.from == endpoint {
            self.to
        } else {
            self.from
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum MovementEndpoint {
    RoadNode(RoadNodeId),
}

impl MovementEndpoint {
    pub fn road_node(self) -> RoadNodeId {
        match self {
            Self::RoadNode(id) => id,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MovementEdgeProfile {
    VehicleLane(VehicleLaneProfile),
    Pedestrian(PedestrianProfile),
    Rail(RailProfile),
    Water(WaterProfile),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VehicleLaneProfile {
    pub lanes_per_direction: u8,
    pub lane_turns: Vec<LaneTurnRule>,
    pub allow_uturn: bool,
    pub speed_limit_kph: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PedestrianProfile;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RailProfile;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WaterProfile;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct MapPosition {
    pub x: i32,
    pub z: i32,
}

impl MapPosition {
    pub fn new(x: i32, z: i32) -> Self {
        Self { x, z }
    }

    pub fn distance_to(self, other: Self) -> f32 {
        let dx = (self.x - other.x) as f32;
        let dz = (self.z - other.z) as f32;
        (dx * dx + dz * dz).sqrt()
    }

    pub fn offset(self, offset: Self) -> Self {
        Self {
            x: self.x + offset.x,
            z: self.z + offset.z,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoadNode {
    pub id: RoadNodeId,
    pub name: String,
    pub position: MapPosition,
    pub has_signal: bool,
}

impl RoadNode {
    pub fn new(
        id: RoadNodeId,
        name: impl Into<String>,
        position: MapPosition,
        has_signal: bool,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            position,
            has_signal,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum RoadKind {
    Street,
    Curved,
    Roundabout,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoadEdge {
    pub id: RoadEdgeId,
    pub name: String,
    pub from: RoadNodeId,
    pub to: RoadNodeId,
    pub geometry: Vec<MapPosition>,
    pub kind: RoadKind,
    pub movement_graphs: Vec<MovementGraph>,
    pub has_sidewalks: bool,
}

impl RoadEdge {
    pub fn new(
        id: RoadEdgeId,
        name: impl Into<String>,
        from: RoadNodeId,
        to: RoadNodeId,
        lanes_per_direction: u8,
        speed_limit_kph: u16,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            from,
            to,
            geometry: Vec::new(),
            kind: RoadKind::Street,
            movement_graphs: vec![MovementGraph::vehicle_lanes(
                MovementEndpoint::RoadNode(from),
                MovementEndpoint::RoadNode(to),
                lanes_per_direction,
                speed_limit_kph,
            )],
            has_sidewalks: true,
        }
    }

    pub fn curved(
        id: RoadEdgeId,
        name: impl Into<String>,
        from: RoadNodeId,
        to: RoadNodeId,
        geometry: Vec<MapPosition>,
        lanes_per_direction: u8,
        speed_limit_kph: u16,
    ) -> Self {
        Self {
            kind: RoadKind::Curved,
            geometry,
            ..Self::new(id, name, from, to, lanes_per_direction, speed_limit_kph)
        }
    }

    pub fn touches(&self, node: RoadNodeId) -> bool {
        self.from == node || self.to == node
    }

    pub fn other(&self, node: RoadNodeId) -> RoadNodeId {
        if self.from == node {
            self.to
        } else {
            self.from
        }
    }

    pub fn vehicle_graph(&self) -> Option<&MovementGraph> {
        self.movement_graphs
            .iter()
            .find(|graph| graph.mode == MovementMode::Vehicle)
    }

    pub fn vehicle_graph_mut(&mut self) -> Option<&mut MovementGraph> {
        self.movement_graphs
            .iter_mut()
            .find(|graph| graph.mode == MovementMode::Vehicle)
    }

    pub fn vehicle_lane_profile(&self) -> Option<&VehicleLaneProfile> {
        self.vehicle_graph()?
            .edges
            .iter()
            .find_map(|edge| match &edge.profile {
                MovementEdgeProfile::VehicleLane(profile) => Some(profile),
                _ => None,
            })
    }

    pub fn vehicle_lane_profile_mut(&mut self) -> Option<&mut VehicleLaneProfile> {
        self.vehicle_graph_mut()?
            .edges
            .iter_mut()
            .find_map(|edge| match &mut edge.profile {
                MovementEdgeProfile::VehicleLane(profile) => Some(profile),
                _ => None,
            })
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Location {
    AtPlace(PlaceId),
    OnTrip {
        from: PlaceId,
        to: PlaceId,
        started_at: Tick,
        eta_seconds: u32,
    },
}

use crate::domain::land_use::PlaceId;
use time::Tick;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct RoadNodeId(pub usize);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct RoadEdgeId(pub usize);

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
    pub lanes_per_direction: u8,
    pub speed_limit_kph: u16,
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
            lanes_per_direction,
            speed_limit_kph,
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

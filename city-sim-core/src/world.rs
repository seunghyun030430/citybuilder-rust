use crate::packets::NavigationPacket;

use time::Tick;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct PersonId(pub usize);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct PlaceId(pub usize);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct RoadNodeId(pub usize);

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct RoadEdgeId(pub usize);

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum PlaceKind {
    Home,
    Work,
}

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
pub struct Place {
    pub id: PlaceId,
    pub name: String,
    pub kind: PlaceKind,
    pub traffic_cell: u16,
    pub road_node: RoadNodeId,
    pub offset: MapPosition,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoadNode {
    pub id: RoadNodeId,
    pub name: String,
    pub position: MapPosition,
    pub has_signal: bool,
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

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Location {
    AtPlace(PlaceId),
    OnTrip { from: PlaceId, to: PlaceId },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PersonIntent {
    Idle,
    WaitingForNavigation {
        destination: PlaceId,
    },
    Commuting {
        destination: PlaceId,
        eta_seconds: u32,
    },
}

#[derive(Debug, Clone)]
pub struct ApplicationMailbox {
    pub navigation: Vec<NavigationPacket>,
}

impl ApplicationMailbox {
    pub fn new() -> Self {
        Self {
            navigation: Vec::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Person {
    pub id: PersonId,
    pub name: String,
    pub home: PlaceId,
    pub work: PlaceId,
    pub location: Location,
    pub intent: PersonIntent,
    pub applications: ApplicationMailbox,
}

impl Person {
    pub fn new(id: PersonId, name: impl Into<String>, home: PlaceId, work: PlaceId) -> Self {
        Self {
            id,
            name: name.into(),
            home,
            work,
            location: Location::AtPlace(home),
            intent: PersonIntent::Idle,
            applications: ApplicationMailbox::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Event {
    pub tick: Tick,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct World {
    pub persons: Vec<Person>,
    pub places: Vec<Place>,
    pub road_nodes: Vec<RoadNode>,
    pub road_edges: Vec<RoadEdge>,
    pub events: Vec<Event>,
}

impl World {
    pub fn tiny_commute_city() -> Self {
        let road_nodes = vec![
            RoadNode::new(RoadNodeId(0), "South Gate", MapPosition::new(0, 420), false),
            RoadNode::new(RoadNodeId(1), "Entry", MapPosition::new(0, 250), false),
            RoadNode::new(RoadNodeId(2), "Center", MapPosition::new(0, 40), true),
            RoadNode::new(RoadNodeId(3), "North", MapPosition::new(0, -190), true),
            RoadNode::new(RoadNodeId(4), "West", MapPosition::new(-260, 40), true),
            RoadNode::new(RoadNodeId(5), "East", MapPosition::new(260, 40), true),
            RoadNode::new(
                RoadNodeId(6),
                "Farm East",
                MapPosition::new(500, -70),
                false,
            ),
            RoadNode::new(
                RoadNodeId(7),
                "Forest West",
                MapPosition::new(-500, -90),
                false,
            ),
            RoadNode::new(
                RoadNodeId(8),
                "Old Town",
                MapPosition::new(-160, -120),
                false,
            ),
            RoadNode::new(RoadNodeId(9), "Market", MapPosition::new(180, -120), false),
        ];
        let road_edges = vec![
            RoadEdge::new(
                RoadEdgeId(0),
                "south-gate-entry",
                RoadNodeId(0),
                RoadNodeId(1),
                1,
                70,
            ),
            RoadEdge::new(
                RoadEdgeId(1),
                "entry-center",
                RoadNodeId(1),
                RoadNodeId(2),
                2,
                50,
            ),
            RoadEdge::new(
                RoadEdgeId(2),
                "center-north",
                RoadNodeId(2),
                RoadNodeId(3),
                2,
                45,
            ),
            RoadEdge::new(
                RoadEdgeId(3),
                "west-center",
                RoadNodeId(4),
                RoadNodeId(2),
                2,
                50,
            ),
            RoadEdge::new(
                RoadEdgeId(4),
                "center-east",
                RoadNodeId(2),
                RoadNodeId(5),
                2,
                50,
            ),
            RoadEdge::new(
                RoadEdgeId(5),
                "east-farm",
                RoadNodeId(5),
                RoadNodeId(6),
                1,
                45,
            ),
            RoadEdge::new(
                RoadEdgeId(6),
                "forest-west",
                RoadNodeId(7),
                RoadNodeId(4),
                1,
                45,
            ),
            RoadEdge::curved(
                RoadEdgeId(7),
                "west-old-town",
                RoadNodeId(4),
                RoadNodeId(8),
                vec![MapPosition::new(-240, -55), MapPosition::new(-160, -120)],
                1,
                35,
            ),
            RoadEdge::curved(
                RoadEdgeId(8),
                "old-town-market",
                RoadNodeId(8),
                RoadNodeId(9),
                vec![
                    MapPosition::new(-50, -170),
                    MapPosition::new(70, -165),
                    MapPosition::new(180, -120),
                ],
                1,
                35,
            ),
            RoadEdge::curved(
                RoadEdgeId(9),
                "market-east",
                RoadNodeId(9),
                RoadNodeId(5),
                vec![MapPosition::new(240, -55), MapPosition::new(260, 40)],
                1,
                35,
            ),
        ];
        let home = Place {
            id: PlaceId(0),
            name: "Home".to_owned(),
            kind: PlaceKind::Home,
            traffic_cell: 4,
            road_node: RoadNodeId(4),
            offset: MapPosition::new(-42, 55),
        };
        let work = Place {
            id: PlaceId(1),
            name: "Office".to_owned(),
            kind: PlaceKind::Work,
            traffic_cell: 5,
            road_node: RoadNodeId(5),
            offset: MapPosition::new(42, -58),
        };
        Self {
            persons: vec![Person::new(PersonId(0), "Min", home.id, work.id)],
            places: vec![home, work],
            road_nodes,
            road_edges,
            events: Vec::new(),
        }
    }

    pub fn place(&self, id: PlaceId) -> &Place {
        &self.places[id.0]
    }

    pub fn road_node(&self, id: RoadNodeId) -> &RoadNode {
        &self.road_nodes[id.0]
    }

    pub fn place_position(&self, id: PlaceId) -> MapPosition {
        let place = self.place(id);
        self.road_node(place.road_node)
            .position
            .offset(place.offset)
    }

    pub fn road_path_between_places(&self, from: PlaceId, to: PlaceId) -> Vec<MapPosition> {
        let origin = self.place(from);
        let destination = self.place(to);
        let mut path = vec![self.place_position(from)];
        path.extend(self.road_path_between_nodes(origin.road_node, destination.road_node));
        path.push(self.place_position(to));
        dedupe_positions(path)
    }

    pub fn road_distance_between_places(&self, from: PlaceId, to: PlaceId) -> Option<f32> {
        let path = self.road_path_between_places(from, to);
        if path.len() < 2 {
            return None;
        }
        Some(
            path.windows(2)
                .map(|segment| segment[0].distance_to(segment[1]))
                .sum(),
        )
    }

    fn road_path_between_nodes(&self, from: RoadNodeId, to: RoadNodeId) -> Vec<MapPosition> {
        if from == to {
            return vec![self.road_node(from).position];
        }

        let node_count = self.road_nodes.len();
        let mut distances = vec![f32::INFINITY; node_count];
        let mut previous: Vec<Option<(RoadNodeId, RoadEdgeId)>> = vec![None; node_count];
        let mut visited = vec![false; node_count];
        distances[from.0] = 0.0;

        for _ in 0..node_count {
            let Some(current_index) = (0..node_count)
                .filter(|index| !visited[*index])
                .min_by(|a, b| distances[*a].total_cmp(&distances[*b]))
            else {
                break;
            };
            if !distances[current_index].is_finite() {
                break;
            }
            if current_index == to.0 {
                break;
            }
            visited[current_index] = true;
            let current = RoadNodeId(current_index);

            for edge in self.road_edges.iter().filter(|edge| edge.touches(current)) {
                let next = edge.other(current);
                let candidate = distances[current_index] + self.road_edge_length(edge);
                if candidate < distances[next.0] {
                    distances[next.0] = candidate;
                    previous[next.0] = Some((current, edge.id));
                }
            }
        }

        if previous[to.0].is_none() {
            return vec![self.road_node(from).position, self.road_node(to).position];
        }

        let mut node_path = Vec::new();
        let mut edge_path = Vec::new();
        let mut current = to;
        node_path.push(current);
        while current != from {
            let Some((prev, edge)) = previous[current.0] else {
                break;
            };
            edge_path.push(edge);
            current = prev;
            node_path.push(current);
        }
        node_path.reverse();
        edge_path.reverse();

        let mut points = Vec::new();
        for (index, edge_id) in edge_path.iter().enumerate() {
            let edge = &self.road_edges[edge_id.0];
            let segment_from = node_path[index];
            points.extend(self.road_edge_path(edge, segment_from));
        }
        dedupe_positions(points)
    }

    pub fn road_edge_path(&self, edge: &RoadEdge, from: RoadNodeId) -> Vec<MapPosition> {
        let mut points = Vec::with_capacity(edge.geometry.len() + 2);
        points.push(self.road_node(edge.from).position);
        points.extend(edge.geometry.iter().copied());
        points.push(self.road_node(edge.to).position);
        if from == edge.to {
            points.reverse();
        }
        points
    }

    fn road_edge_length(&self, edge: &RoadEdge) -> f32 {
        self.road_edge_path(edge, edge.from)
            .windows(2)
            .map(|segment| segment[0].distance_to(segment[1]))
            .sum()
    }

    pub fn person_mut(&mut self, id: PersonId) -> &mut Person {
        &mut self.persons[id.0]
    }

    pub fn log(&mut self, tick: Tick, text: impl Into<String>) {
        self.events.push(Event {
            tick,
            text: text.into(),
        });
    }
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

    fn touches(&self, node: RoadNodeId) -> bool {
        self.from == node || self.to == node
    }

    fn other(&self, node: RoadNodeId) -> RoadNodeId {
        if self.from == node {
            self.to
        } else {
            self.from
        }
    }
}

fn dedupe_positions(points: Vec<MapPosition>) -> Vec<MapPosition> {
    let mut deduped = Vec::with_capacity(points.len());
    for point in points {
        if deduped.last() != Some(&point) {
            deduped.push(point);
        }
    }
    deduped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiny_commute_city_has_a_source_of_truth_road_network() {
        let world = World::tiny_commute_city();

        assert!(world.road_nodes.len() >= 8);
        assert!(world.road_edges.len() >= 7);
        assert!(world
            .road_edges
            .iter()
            .all(|edge| edge.lanes_per_direction > 0));
        assert!(world.road_edges.iter().all(|edge| edge.speed_limit_kph > 0));
    }

    #[test]
    fn places_resolve_to_road_attached_positions() {
        let world = World::tiny_commute_city();

        let home = world.place_position(PlaceId(0));
        let home_node = world.road_node(world.place(PlaceId(0)).road_node).position;

        assert_ne!(home, home_node);
        assert_eq!(home, home_node.offset(world.place(PlaceId(0)).offset));
    }

    #[test]
    fn road_path_between_places_uses_network_nodes() {
        let world = World::tiny_commute_city();
        let path = world.road_path_between_places(PlaceId(0), PlaceId(1));

        assert!(path.len() > 3);
        assert_eq!(
            path.first().copied(),
            Some(world.place_position(PlaceId(0)))
        );
        assert_eq!(path.last().copied(), Some(world.place_position(PlaceId(1))));
        assert!(world
            .road_distance_between_places(PlaceId(0), PlaceId(1))
            .is_some_and(|distance| distance > 100.0));
    }
}

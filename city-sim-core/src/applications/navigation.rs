use super::SimulationPacketContext;
use crate::graph::{Graph, GraphLink};
use crate::packets::{NavigationPacket, RoutePlan, SimulationPacket};
use crate::world::{
    EdgeTravelDirection, LaneTurn, LaneTurnRule, MapPosition, MovementEdge, MovementEdgeProfile,
    MovementMode, PlaceId, RoadNodeId, VehicleLaneProfile, World,
};
use packet::{Packet, PacketHandler, Priority};
use time::Tick;

const LANE_ROUTE_LANE_CHANGE_PENALTY_SECONDS: f32 = 0.75;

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
        let SimulationPacket::NavigationQuery(nav) = &packet.payload else {
            return None;
        };

        let route = self
            .map
            .route_between_places(nav.origin, nav.destination)
            .unwrap_or_else(|| NavigationRoute {
                meters: 500.0,
                path: Vec::new(),
                plan: RoutePlan::empty(),
            });
        let estimated_seconds =
            (route.meters / context.observation.traffic.average_speed_mps).round() as u32;

        Some(vec![Packet::new(
            tick,
            tick + self.navigation_latency_ticks,
            Priority::Normal,
            SimulationPacket::NavigationPacket(NavigationPacket {
                requester: nav.requester,
                origin: nav.origin,
                destination: nav.destination,
                estimated_seconds,
                path: route.path,
                route_plan: route.plan,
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
    vehicle_lanes: VehicleLaneGraph,
}

impl NavigationMap {
    pub fn empty() -> Self {
        Self {
            places: Vec::new(),
            nodes: Vec::new(),
            vehicle_lanes: VehicleLaneGraph::empty(),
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
            vehicle_lanes: VehicleLaneGraph::from_world(world),
        }
    }

    pub fn distance_between_places(&self, from: PlaceId, to: PlaceId) -> Option<f32> {
        self.route_between_places(from, to)
            .map(|route| route.meters)
    }

    pub fn route_between_places(&self, from: PlaceId, to: PlaceId) -> Option<NavigationRoute> {
        let origin = self.place(from)?;
        let destination = self.place(to)?;
        let plan = self
            .vehicle_lanes
            .lane_route_plan_between_nodes(origin.road_node, destination.road_node)?;
        let mut path = Vec::with_capacity(plan.node_ids.len() + 2);
        path.push(origin.position);
        path.extend(
            plan.node_ids
                .iter()
                .filter_map(|node| self.node(*node).map(|node| node.position)),
        );
        path.push(destination.position);
        let path = dedupe_positions(path);
        let meters = path
            .windows(2)
            .map(|segment| segment[0].distance_to(segment[1]))
            .sum();
        Some(NavigationRoute { meters, path, plan })
    }

    fn place(&self, id: PlaceId) -> Option<&NavigationPlace> {
        self.places.iter().find(|place| place.id == id)
    }

    fn node(&self, id: RoadNodeId) -> Option<&NavigationNode> {
        self.nodes.get(id.0).filter(|node| node.id == id)
    }
}

#[derive(Debug, Clone)]
struct VehicleLaneGraph {
    nodes: Vec<NavigationNode>,
    edges: Vec<VehicleLaneGraphEdge>,
}

impl VehicleLaneGraph {
    fn empty() -> Self {
        Self {
            nodes: Vec::new(),
            edges: Vec::new(),
        }
    }

    fn from_world(world: &World) -> Self {
        Self {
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
                .flat_map(|road| {
                    let length = world
                        .road_edge_path(road, road.from)
                        .windows(2)
                        .map(|segment| segment[0].distance_to(segment[1]))
                        .sum();
                    road.movement_graphs
                        .iter()
                        .filter(|graph| graph.mode == MovementMode::Vehicle)
                        .flat_map(move |graph| {
                            graph.edges.iter().filter_map(move |edge| {
                                let MovementEdgeProfile::VehicleLane(profile) = &edge.profile
                                else {
                                    return None;
                                };
                                Some(VehicleLaneGraphEdge::from_movement_edge(
                                    edge, profile, length,
                                ))
                            })
                        })
                })
                .collect(),
        }
    }

    fn lane_route_plan_between_nodes(&self, from: RoadNodeId, to: RoadNodeId) -> Option<RoutePlan> {
        if from == to {
            return Some(RoutePlan {
                node_ids: vec![from],
                exit_lanes: Vec::new(),
                cost_seconds: 0,
                initial_lane_index: None,
            });
        }

        let start = LaneRouteSearchState {
            node_id: from,
            previous_node_id: None,
            incoming_lane_index: None,
        };
        let path = self.dijkstra(start, |state| state.node_id == to)?;
        let collapsed = collapse_lane_route_state_path(path.states);
        let exit_lanes: Vec<u8> = collapsed
            .iter()
            .skip(1)
            .map(|state| state.incoming_lane_index.unwrap_or(0))
            .collect();
        Some(RoutePlan {
            node_ids: collapsed.iter().map(|state| state.node_id).collect(),
            initial_lane_index: exit_lanes.first().copied(),
            exit_lanes,
            cost_seconds: path.cost.round().max(0.0) as u32,
        })
    }

    fn expand_lane_route_state(
        &self,
        state: LaneRouteSearchState,
    ) -> Vec<GraphLink<LaneRouteSearchState>> {
        let mut candidates = Vec::new();
        self.add_in_edge_lane_change_links(state, &mut candidates);

        for edge in self.edges.iter().filter(|edge| edge.touches(state.node_id)) {
            let neighbor = edge.other(state.node_id);
            let turn_penalty = self.lane_route_turn_penalty_seconds(state, neighbor);
            for lane_index in self.candidate_outgoing_lane_indexes(state, neighbor, edge) {
                candidates.push(GraphLink::new(
                    LaneRouteSearchState {
                        node_id: neighbor,
                        previous_node_id: Some(state.node_id),
                        incoming_lane_index: Some(lane_index),
                    },
                    edge.travel_time_seconds() + turn_penalty,
                ));
            }
        }
        candidates
    }

    fn add_in_edge_lane_change_links(
        &self,
        state: LaneRouteSearchState,
        candidates: &mut Vec<GraphLink<LaneRouteSearchState>>,
    ) {
        let (Some(previous_node), Some(current_lane)) =
            (state.previous_node_id, state.incoming_lane_index)
        else {
            return;
        };
        let Some(incoming_edge) = self.edge_between(previous_node, state.node_id) else {
            return;
        };
        for lane_index in 0..incoming_edge.lanes_per_direction {
            if lane_index == current_lane {
                continue;
            }
            candidates.push(GraphLink::new(
                LaneRouteSearchState {
                    incoming_lane_index: Some(lane_index),
                    ..state
                },
                f32::from(lane_index.abs_diff(current_lane))
                    * LANE_ROUTE_LANE_CHANGE_PENALTY_SECONDS,
            ));
        }
    }

    fn candidate_outgoing_lane_indexes(
        &self,
        state: LaneRouteSearchState,
        neighbor: RoadNodeId,
        outgoing_edge: &VehicleLaneGraphEdge,
    ) -> Vec<u8> {
        if state.previous_node_id.is_none() {
            return lane_range(outgoing_edge.lanes_per_direction);
        }

        let Some(previous_node) = state.previous_node_id else {
            return lane_range(outgoing_edge.lanes_per_direction);
        };

        if let Some(incoming_lane) = state.incoming_lane_index {
            if !self.incoming_lane_allows_turn(
                previous_node,
                state.node_id,
                neighbor,
                incoming_lane,
            ) {
                return Vec::new();
            }
            return vec![clamp_lane_index(
                outgoing_lane_index_for_turn(
                    self.turn_movement(previous_node, state.node_id, neighbor),
                    incoming_lane,
                    outgoing_edge.lanes_per_direction,
                ),
                outgoing_edge.lanes_per_direction,
            )];
        }

        let Some(incoming_edge) = self.edge_between(previous_node, state.node_id) else {
            return Vec::new();
        };
        let mut lanes = Vec::new();
        for incoming_lane in 0..incoming_edge.lanes_per_direction {
            if !self.incoming_lane_allows_turn(
                previous_node,
                state.node_id,
                neighbor,
                incoming_lane,
            ) {
                continue;
            }
            let outgoing_lane = clamp_lane_index(
                outgoing_lane_index_for_turn(
                    self.turn_movement(previous_node, state.node_id, neighbor),
                    incoming_lane,
                    outgoing_edge.lanes_per_direction,
                ),
                outgoing_edge.lanes_per_direction,
            );
            if !lanes.contains(&outgoing_lane) {
                lanes.push(outgoing_lane);
            }
        }
        lanes
    }

    fn incoming_lane_allows_turn(
        &self,
        previous_node: RoadNodeId,
        intersection_node: RoadNodeId,
        next_node: RoadNodeId,
        incoming_lane: u8,
    ) -> bool {
        let Some(incoming_edge) = self.edge_between(previous_node, intersection_node) else {
            return false;
        };
        let Some(direction) = incoming_edge.travel_direction(previous_node, intersection_node)
        else {
            return false;
        };
        self.lane_turn_options(incoming_edge, direction, incoming_lane)
            .contains(&self.turn_movement(previous_node, intersection_node, next_node))
    }

    fn lane_turn_options(
        &self,
        edge: &VehicleLaneGraphEdge,
        direction: EdgeTravelDirection,
        lane_index: u8,
    ) -> Vec<LaneTurn> {
        if let Some(rule) = edge
            .lane_turns
            .iter()
            .find(|rule| rule.direction == direction && rule.lane_index == lane_index)
        {
            return rule
                .turns
                .iter()
                .copied()
                .filter(|turn| *turn != LaneTurn::UTurn || (edge.allow_uturn && lane_index == 0))
                .collect();
        }

        if edge.lanes_per_direction <= 1 {
            let mut turns = vec![LaneTurn::Left, LaneTurn::Straight, LaneTurn::Right];
            if edge.allow_uturn {
                turns.push(LaneTurn::UTurn);
            }
            return turns;
        }

        if lane_index == 0 {
            let mut turns = vec![LaneTurn::Left, LaneTurn::Straight];
            if edge.allow_uturn {
                turns.push(LaneTurn::UTurn);
            }
            return turns;
        }

        if lane_index >= edge.lanes_per_direction - 1 {
            return vec![LaneTurn::Right, LaneTurn::Straight];
        }

        vec![LaneTurn::Straight]
    }

    fn lane_route_turn_penalty_seconds(
        &self,
        state: LaneRouteSearchState,
        neighbor: RoadNodeId,
    ) -> f32 {
        let Some(previous_node) = state.previous_node_id else {
            return 0.0;
        };
        match self.turn_movement(previous_node, state.node_id, neighbor) {
            LaneTurn::Straight => 1.0,
            LaneTurn::Right => 2.0,
            LaneTurn::Left => 5.0,
            LaneTurn::UTurn => 15.0,
        }
    }

    fn turn_movement(
        &self,
        previous_node: RoadNodeId,
        intersection_node: RoadNodeId,
        next_node: RoadNodeId,
    ) -> LaneTurn {
        if previous_node == next_node {
            return LaneTurn::UTurn;
        }

        let previous = self.node(previous_node).map(|node| node.position);
        let intersection = self.node(intersection_node).map(|node| node.position);
        let next = self.node(next_node).map(|node| node.position);
        let (Some(previous), Some(intersection), Some(next)) = (previous, intersection, next)
        else {
            return LaneTurn::Straight;
        };

        let inbound = normalized_direction(previous, intersection);
        let outbound = normalized_direction(intersection, next);
        let dot = inbound.0 * outbound.0 + inbound.1 * outbound.1;
        let cross = inbound.0 * outbound.1 - inbound.1 * outbound.0;

        if dot > 0.72 {
            LaneTurn::Straight
        } else if cross > 0.0 {
            LaneTurn::Right
        } else {
            LaneTurn::Left
        }
    }

    fn node(&self, id: RoadNodeId) -> Option<&NavigationNode> {
        self.nodes.get(id.0).filter(|node| node.id == id)
    }

    fn edge_between(&self, from: RoadNodeId, to: RoadNodeId) -> Option<&VehicleLaneGraphEdge> {
        self.edges
            .iter()
            .find(|edge| edge.touches(from) && edge.touches(to))
    }
}

impl Graph for VehicleLaneGraph {
    type State = LaneRouteSearchState;

    fn neighbors(&self, state: Self::State) -> Vec<GraphLink<Self::State>> {
        self.expand_lane_route_state(state)
    }
}

#[derive(Debug, Clone)]
pub struct NavigationRoute {
    pub meters: f32,
    pub path: Vec<MapPosition>,
    pub plan: RoutePlan,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
struct LaneRouteSearchState {
    node_id: RoadNodeId,
    previous_node_id: Option<RoadNodeId>,
    incoming_lane_index: Option<u8>,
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

fn collapse_lane_route_state_path(states: Vec<LaneRouteSearchState>) -> Vec<LaneRouteSearchState> {
    let mut collapsed: Vec<LaneRouteSearchState> = Vec::with_capacity(states.len());
    for state in states {
        if let Some(previous) = collapsed.last_mut() {
            if previous.node_id == state.node_id
                && previous.previous_node_id == state.previous_node_id
            {
                *previous = state;
                continue;
            }
        }
        collapsed.push(state);
    }
    collapsed
}

fn lane_range(lane_count: u8) -> Vec<u8> {
    (0..lane_count.max(1)).collect()
}

fn outgoing_lane_index_for_turn(turn: LaneTurn, incoming_lane: u8, lane_count: u8) -> u8 {
    match turn {
        LaneTurn::Left | LaneTurn::UTurn => 0,
        LaneTurn::Right => lane_count.saturating_sub(1),
        LaneTurn::Straight => incoming_lane.min(lane_count.saturating_sub(1)),
    }
}

fn clamp_lane_index(lane_index: u8, lane_count: u8) -> u8 {
    lane_index.min(lane_count.saturating_sub(1))
}

fn normalized_direction(from: MapPosition, to: MapPosition) -> (f32, f32) {
    let dx = (to.x - from.x) as f32;
    let dz = (to.z - from.z) as f32;
    let length = (dx * dx + dz * dz).sqrt();
    if length <= f32::EPSILON {
        (0.0, 0.0)
    } else {
        (dx / length, dz / length)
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

#[derive(Debug, Clone)]
struct VehicleLaneGraphEdge {
    from: RoadNodeId,
    to: RoadNodeId,
    lanes_per_direction: u8,
    lane_turns: Vec<LaneTurnRule>,
    allow_uturn: bool,
    speed_limit_kph: u16,
    length: f32,
}

impl VehicleLaneGraphEdge {
    fn from_movement_edge(edge: &MovementEdge, profile: &VehicleLaneProfile, length: f32) -> Self {
        Self {
            from: edge.from.road_node(),
            to: edge.to.road_node(),
            lanes_per_direction: profile.lanes_per_direction.max(1),
            lane_turns: profile.lane_turns.clone(),
            allow_uturn: profile.allow_uturn,
            speed_limit_kph: profile.speed_limit_kph,
            length,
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

    fn travel_direction(&self, from: RoadNodeId, to: RoadNodeId) -> Option<EdgeTravelDirection> {
        if self.from == from && self.to == to {
            Some(EdgeTravelDirection::Forward)
        } else if self.to == from && self.from == to {
            Some(EdgeTravelDirection::Backward)
        } else {
            None
        }
    }

    fn travel_time_seconds(&self) -> f32 {
        let meters_per_second = f32::from(self.speed_limit_kph.max(1)) / 3.6;
        self.length / meters_per_second
    }
}

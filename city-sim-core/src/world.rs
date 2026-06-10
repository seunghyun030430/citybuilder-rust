pub use crate::domain::economy::{
    Account, AccountHolder, AccountId, Company, CompanyId, CompanyTaxTreatment, EconomicEntityId,
    Employment, EmploymentId, EmploymentWorker, LedgerReason, LedgerTransaction, LegalEntity,
    Money,
};
pub use crate::domain::government::{Government, GovernmentId};
pub use crate::domain::land_use::{
    Building, BuildingId, BuildingUnit, BuildingUnitId, Lease, LeaseId, Place, PlaceId, PlaceKind,
    ZoneKind,
};
pub use crate::domain::mobility::{
    Location, MapPosition, RoadEdge, RoadEdgeId, RoadKind, RoadNode, RoadNodeId,
};
pub use crate::domain::population::{
    ApplicationMailbox, Household, HouseholdId, HouseholdMember, HouseholdMemberId, Person,
    PersonId, PersonIntent, TaxFilingUnit, TaxFilingUnitId,
};

use time::Tick;

#[derive(Debug, Clone)]
pub struct Event {
    pub tick: Tick,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct World {
    pub persons: Vec<Person>,
    pub households: Vec<Household>,
    pub household_members: Vec<HouseholdMember>,
    pub tax_filing_units: Vec<TaxFilingUnit>,
    pub accounts: Vec<Account>,
    pub ledger: Vec<LedgerTransaction>,
    pub companies: Vec<Company>,
    pub employments: Vec<Employment>,
    pub governments: Vec<Government>,
    pub buildings: Vec<Building>,
    pub building_units: Vec<BuildingUnit>,
    pub leases: Vec<Lease>,
    pub places: Vec<Place>,
    pub road_nodes: Vec<RoadNode>,
    pub road_edges: Vec<RoadEdge>,
    pub events: Vec<Event>,
}

impl World {
    pub fn tiny_commute_city() -> Self {
        let (road_nodes, road_edges) = build_study_grid_network();
        let home = Place {
            id: PlaceId(0),
            name: "Home".to_owned(),
            kind: PlaceKind::Home,
            traffic_cell: 0,
            road_node: grid_node_id(0, 0),
            offset: MapPosition::new(-48, 48),
        };
        let work = Place {
            id: PlaceId(1),
            name: "Office".to_owned(),
            kind: PlaceKind::Work,
            traffic_cell: 15,
            road_node: grid_node_id(3, 3),
            offset: MapPosition::new(48, -48),
        };

        let household_id = HouseholdId(0);
        let member_id = HouseholdMemberId(0);
        let filing_unit_id = TaxFilingUnitId(0);
        let household_account = AccountId(0);

        Self {
            persons: vec![
                Person::new(PersonId(0), "Min", home.id, work.id).with_household(household_id)
            ],
            households: vec![Household {
                id: household_id,
                name: "Min Household".to_owned(),
                account: household_account,
                members: vec![member_id],
                home_lease: None,
            }],
            household_members: vec![HouseholdMember {
                id: member_id,
                person: PersonId(0),
                filing_unit: filing_unit_id,
                employment: None,
            }],
            tax_filing_units: vec![TaxFilingUnit {
                id: filing_unit_id,
                members: vec![member_id],
                payer_account: household_account,
            }],
            accounts: vec![Account::new(
                household_account,
                EconomicEntityId::Household(household_id),
                Money(10_000),
            )],
            ledger: Vec::new(),
            companies: Vec::new(),
            employments: Vec::new(),
            governments: Vec::new(),
            buildings: Vec::new(),
            building_units: Vec::new(),
            leases: Vec::new(),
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

const STUDY_GRID_SIZE: usize = 4;
const STUDY_GRID_SPACING: i32 = 220;

fn build_study_grid_network() -> (Vec<RoadNode>, Vec<RoadEdge>) {
    let mut nodes = Vec::with_capacity(STUDY_GRID_SIZE * STUDY_GRID_SIZE);
    let center_offset = (STUDY_GRID_SIZE as i32 - 1) * STUDY_GRID_SPACING / 2;

    for row in 0..STUDY_GRID_SIZE {
        for col in 0..STUDY_GRID_SIZE {
            let id = grid_node_id(row, col);
            let position = MapPosition::new(
                col as i32 * STUDY_GRID_SPACING - center_offset,
                row as i32 * STUDY_GRID_SPACING - center_offset,
            );
            nodes.push(RoadNode::new(
                id,
                format!("Grid {}-{}", row, col),
                position,
                (row == 1 || row == 2) && (col == 1 || col == 2),
            ));
        }
    }

    let mut edges = Vec::new();
    for row in 0..STUDY_GRID_SIZE {
        for col in 0..STUDY_GRID_SIZE {
            if col + 1 < STUDY_GRID_SIZE {
                edges.push(RoadEdge::new(
                    RoadEdgeId(edges.len()),
                    format!("grid-{}-{}-east", row, col),
                    grid_node_id(row, col),
                    grid_node_id(row, col + 1),
                    1,
                    40,
                ));
            }
            if row + 1 < STUDY_GRID_SIZE {
                edges.push(RoadEdge::new(
                    RoadEdgeId(edges.len()),
                    format!("grid-{}-{}-south", row, col),
                    grid_node_id(row, col),
                    grid_node_id(row + 1, col),
                    1,
                    40,
                ));
            }
        }
    }

    (nodes, edges)
}

fn grid_node_id(row: usize, col: usize) -> RoadNodeId {
    RoadNodeId(row * STUDY_GRID_SIZE + col)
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

        assert_eq!(world.road_nodes.len(), 16);
        assert_eq!(world.road_edges.len(), 24);
        assert!(world
            .road_edges
            .iter()
            .all(|edge| edge.lanes_per_direction > 0));
        assert!(world.road_edges.iter().all(|edge| edge.speed_limit_kph > 0));
    }

    #[test]
    fn tiny_commute_city_has_household_and_account_foundation() {
        let world = World::tiny_commute_city();

        assert_eq!(world.persons[0].household, Some(world.households[0].id));
        assert_eq!(
            world.households[0].members,
            vec![world.household_members[0].id]
        );
        assert_eq!(
            world.tax_filing_units[0].members,
            vec![world.household_members[0].id]
        );
        assert_eq!(
            world.accounts[0].owner,
            EconomicEntityId::Household(HouseholdId(0))
        );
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

        assert!(path.len() >= 8);
        assert_eq!(
            path.first().copied(),
            Some(world.place_position(PlaceId(0)))
        );
        assert_eq!(path.last().copied(), Some(world.place_position(PlaceId(1))));
        assert!(world
            .road_distance_between_places(PlaceId(0), PlaceId(1))
            .is_some_and(|distance| distance > 1_300.0 && distance < 1_600.0));
    }
}

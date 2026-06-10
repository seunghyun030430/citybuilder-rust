use super::*;

#[test]
fn tiny_commute_city_has_a_source_of_truth_road_network() {
    let world = World::tiny_commute_city();

    assert_eq!(world.road_nodes.len(), 16);
    assert_eq!(world.road_edges.len(), 24);
    assert!(world.road_edges.iter().all(|edge| edge
        .vehicle_lane_profile()
        .is_some_and(|profile| profile.lanes_per_direction > 0)));
    assert!(world.road_edges.iter().all(|edge| edge
        .vehicle_lane_profile()
        .is_some_and(|profile| profile.speed_limit_kph > 0)));
    assert!(world
        .road_edges
        .iter()
        .all(|edge| edge.vehicle_graph().is_some()));
}

#[test]
fn tiny_commute_city_has_household_and_account_foundation() {
    let world = World::tiny_commute_city();

    assert_eq!(world.players[0].id, PlayerId(0));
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

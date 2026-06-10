use super::*;
use crate::observer::Observer;
use crate::packets::{NavigationPacket, NavigationQuery, NavigationRequester, RoutePlan};
use crate::world::{
    EdgeTravelDirection, LaneTurn, LaneTurnRule, MapPosition, Place, PlaceId, PlaceKind, RoadEdge,
    RoadEdgeId, RoadNode, RoadNodeId, World,
};
use packet::{Packet, Priority};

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
            requester: NavigationRequester::Person(context.world.persons[0].id),
            origin: context.world.persons[0].home,
            destination: context.world.persons[0].work,
        }),
    );

    let emitted = system.handle(10, &mut context, &query).expect("response");

    match &emitted[0].payload {
        SimulationPacket::NavigationPacket(nav) => {
            assert_eq!(
                nav.requester,
                NavigationRequester::Person(context.world.persons[0].id)
            );
            assert_eq!(nav.source_observed_at, 10);
            assert!(nav.path.len() >= 2);
            assert!(nav.route_plan.node_ids.len() >= 2);
            assert_eq!(
                nav.route_plan.exit_lanes.len(),
                nav.route_plan.node_ids.len() - 1
            );
            assert!(nav.route_plan.exit_lanes.iter().all(|lane| *lane == 0));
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
    let route = map
        .route_between_places(world.persons[0].home, world.persons[0].work)
        .expect("lane route");
    assert!(route.path.len() >= 8);
    assert_eq!(route.plan.exit_lanes.len(), route.plan.node_ids.len() - 1);
    assert!(route.plan.exit_lanes.iter().all(|lane| *lane == 0));
}

#[test]
fn lane_route_selects_a_lane_that_can_make_the_next_turn() {
    let mut world = World::tiny_commute_city();
    world.road_nodes = vec![
        RoadNode::new(RoadNodeId(0), "A", MapPosition::new(0, 0), false),
        RoadNode::new(RoadNodeId(1), "B", MapPosition::new(100, 0), false),
        RoadNode::new(RoadNodeId(2), "C", MapPosition::new(100, 100), false),
    ];
    let mut approach = RoadEdge::new(
        RoadEdgeId(0),
        "approach",
        RoadNodeId(0),
        RoadNodeId(1),
        2,
        40,
    );
    approach
        .vehicle_lane_profile_mut()
        .expect("vehicle lane profile")
        .lane_turns = vec![
        LaneTurnRule {
            direction: EdgeTravelDirection::Forward,
            lane_index: 0,
            turns: vec![LaneTurn::Straight],
        },
        LaneTurnRule {
            direction: EdgeTravelDirection::Forward,
            lane_index: 1,
            turns: vec![LaneTurn::Right],
        },
    ];
    world.road_edges = vec![
        approach,
        RoadEdge::new(RoadEdgeId(1), "exit", RoadNodeId(1), RoadNodeId(2), 1, 40),
    ];
    world.places = lane_test_places(RoadNodeId(0), RoadNodeId(2));

    let route = NavigationMap::from_world(&world)
        .route_between_places(PlaceId(0), PlaceId(1))
        .expect("route");

    assert_eq!(
        route.plan.node_ids,
        vec![RoadNodeId(0), RoadNodeId(1), RoadNodeId(2)]
    );
    assert_eq!(route.plan.initial_lane_index, Some(1));
    assert_eq!(route.plan.exit_lanes, vec![1, 0]);
}

#[test]
fn lane_route_uses_an_alternate_path_when_turn_rules_block_the_short_path() {
    let mut world = World::tiny_commute_city();
    world.road_nodes = vec![
        RoadNode::new(RoadNodeId(0), "A", MapPosition::new(0, 0), false),
        RoadNode::new(RoadNodeId(1), "B", MapPosition::new(100, 0), false),
        RoadNode::new(RoadNodeId(2), "C", MapPosition::new(100, 100), false),
        RoadNode::new(RoadNodeId(3), "D", MapPosition::new(0, 120), false),
    ];
    let mut blocked_approach = RoadEdge::new(
        RoadEdgeId(0),
        "blocked-approach",
        RoadNodeId(0),
        RoadNodeId(1),
        2,
        40,
    );
    blocked_approach
        .vehicle_lane_profile_mut()
        .expect("vehicle lane profile")
        .lane_turns = vec![
        LaneTurnRule {
            direction: EdgeTravelDirection::Forward,
            lane_index: 0,
            turns: vec![LaneTurn::Straight],
        },
        LaneTurnRule {
            direction: EdgeTravelDirection::Forward,
            lane_index: 1,
            turns: vec![LaneTurn::Straight],
        },
    ];
    world.road_edges = vec![
        blocked_approach,
        RoadEdge::new(
            RoadEdgeId(1),
            "blocked-exit",
            RoadNodeId(1),
            RoadNodeId(2),
            1,
            40,
        ),
        RoadEdge::new(
            RoadEdgeId(2),
            "alternate-approach",
            RoadNodeId(0),
            RoadNodeId(3),
            1,
            40,
        ),
        RoadEdge::new(
            RoadEdgeId(3),
            "alternate-exit",
            RoadNodeId(3),
            RoadNodeId(2),
            1,
            40,
        ),
    ];
    world.places = lane_test_places(RoadNodeId(0), RoadNodeId(2));

    let route = NavigationMap::from_world(&world)
        .route_between_places(PlaceId(0), PlaceId(1))
        .expect("route");

    assert_eq!(
        route.plan.node_ids,
        vec![RoadNodeId(0), RoadNodeId(3), RoadNodeId(2)]
    );
    assert_eq!(route.plan.exit_lanes, vec![0, 0]);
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
            requester: NavigationRequester::Person(person),
            origin: context.world.persons[0].home,
            destination: context.world.persons[0].work,
            estimated_seconds: 40,
            path: Vec::new(),
            route_plan: RoutePlan::empty(),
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

#[test]
fn application_mailbox_handler_delivers_player_navigation_packets() {
    let mut world = World::tiny_commute_city();
    let observation = Observer::observe(&world, 10);
    let player = world.players[0].id;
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
            requester: NavigationRequester::Player(player),
            origin: context.world.persons[0].home,
            destination: context.world.persons[0].work,
            estimated_seconds: 44,
            path: Vec::new(),
            route_plan: RoutePlan::empty(),
            confidence_percent: 80,
            source_observed_at: 10,
        }),
    );

    system
        .handle(10, &mut context, &packet)
        .expect("packet handled");

    assert_eq!(
        context.world.players[0].applications.navigation.responses[0].estimated_seconds,
        44
    );
}

fn lane_test_places(origin_node: RoadNodeId, destination_node: RoadNodeId) -> Vec<Place> {
    vec![
        Place {
            id: PlaceId(0),
            name: "Origin".to_owned(),
            kind: PlaceKind::Home,
            traffic_cell: 0,
            road_node: origin_node,
            offset: MapPosition::new(0, 0),
        },
        Place {
            id: PlaceId(1),
            name: "Destination".to_owned(),
            kind: PlaceKind::Work,
            traffic_cell: 1,
            road_node: destination_node,
            offset: MapPosition::new(0, 0),
        },
    ]
}

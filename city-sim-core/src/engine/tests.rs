use super::*;
use crate::packets::NavigationRequester;
use crate::trace_adapter::PACKET_QUEUE;
use crate::world::PersonIntent;
use packet::{Packet, Priority};

#[test]
fn application_packet_arrives_before_the_next_decision_that_uses_it() {
    let mut engine = SimulationEngine::new(World::tiny_commute_city());

    engine.tick();
    assert!(matches!(engine.world.persons[0].intent, PersonIntent::Idle));

    engine.tick();
    assert!(matches!(
        engine.world.persons[0].intent,
        PersonIntent::WaitingForNavigation { .. }
    ));
    assert_eq!(engine.pending_query_count(), 1);

    engine.tick();
    assert_eq!(engine.pending_query_count(), 0);
    assert_eq!(engine.pending_response_count(), 1);
    assert!(matches!(
        engine.world.persons[0].intent,
        PersonIntent::WaitingForNavigation { .. }
    ));

    engine.tick();
    assert_eq!(engine.pending_response_count(), 0);
    assert!(matches!(
        engine.world.persons[0].intent,
        PersonIntent::Commuting { .. }
    ));
}

#[test]
fn due_queries_are_processed_to_a_barrier_before_decisions() {
    let mut engine = SimulationEngine::new(World::tiny_commute_city());
    engine.time.set_current_tick(10);

    let person = engine.world.persons[0].id;
    let home = engine.world.persons[0].home;
    let work = engine.world.persons[0].work;
    engine.world.persons[0].intent = PersonIntent::WaitingForNavigation { destination: work };
    engine.packets.send(Packet::new(
        9,
        10,
        Priority::Normal,
        SimulationPacket::NavigationQuery(crate::packets::NavigationQuery {
            requester: NavigationRequester::Person(person),
            origin: home,
            destination: work,
        }),
    ));

    engine.tick();

    assert_eq!(engine.pending_query_count(), 0);
    assert_eq!(engine.pending_response_count(), 1);
}

#[test]
fn player_navigation_request_round_trips_through_packet_runtime() {
    let mut engine = SimulationEngine::new(World::tiny_commute_city());
    let player = engine.world.players[0].id;
    let origin = engine.world.persons[0].home;
    let destination = engine.world.persons[0].work;

    engine.request_player_navigation(player, origin, destination);
    assert_eq!(engine.pending_query_count(), 1);

    engine.tick();
    assert_eq!(engine.pending_query_count(), 0);
    assert_eq!(engine.pending_response_count(), 1);
    assert!(engine.player_navigation_responses(player).is_empty());

    engine.tick();
    let responses = engine.player_navigation_responses(player);
    assert_eq!(responses.len(), 1);
    assert_eq!(responses[0].requester, NavigationRequester::Player(player));
    assert_eq!(responses[0].origin, origin);
    assert_eq!(responses[0].destination, destination);
    assert!(responses[0].path.len() >= 2);
}

#[test]
fn trace_events_are_domain_agnostic_queue_snapshots() {
    let mut engine = SimulationEngine::new(World::tiny_commute_city());

    let tick = engine.tick_with_trace();

    assert!(tick
        .events
        .iter()
        .all(|event| { event.queues.iter().any(|queue| queue.name == PACKET_QUEUE) }));
}

#[test]
fn render_snapshot_exposes_renderer_boundary_without_world_access() {
    let mut engine = SimulationEngine::new(World::tiny_commute_city());
    engine.tick();

    let snapshot = engine.render_snapshot();

    assert_eq!(snapshot.tick, engine.time.current_tick());
    assert_eq!(snapshot.places.len(), 2);
    assert_eq!(snapshot.players.len(), 1);
    assert!(!snapshot.road_nodes.is_empty());
    assert!(!snapshot.road_edges.is_empty());
    assert_eq!(snapshot.persons.len(), 1);
    assert_eq!(
        snapshot.queues.pending_queries,
        engine.pending_query_count()
    );
    assert_eq!(
        snapshot.queues.pending_responses,
        engine.pending_response_count()
    );
    assert_eq!(snapshot.persons[0].person_id, engine.world.persons[0].id);
    assert_eq!(snapshot.places[0].place_id, engine.world.places[0].id);
    assert_eq!(
        snapshot.places[0].position,
        engine
            .world
            .place_position(engine.world.places[0].id)
            .into()
    );
}

#[test]
fn start_commute_action_records_trip_timing() {
    let mut engine = SimulationEngine::new(World::tiny_commute_city());
    engine.time.set_current_tick(20);

    let person = engine.world.persons[0].id;
    let work = engine.world.persons[0].work;
    engine.commit(
        20,
        vec![AgentAction::StartCommute {
            person,
            destination: work,
            eta_seconds: 3,
        }],
    );

    assert!(matches!(
        engine.world.persons[0].location,
        Location::OnTrip {
            to,
            started_at: 20,
            eta_seconds: 3,
            ..
        } if to == work
    ));
}

use super::*;

#[test]
fn simulation_packets_declare_their_target_actor_class() {
    let query = SimulationPacket::NavigationQuery(NavigationQuery {
        requester: NavigationRequester::Person(PersonId(3)),
        origin: PlaceId(1),
        destination: PlaceId(2),
    });
    let response = SimulationPacket::NavigationPacket(NavigationPacket {
        requester: NavigationRequester::Person(PersonId(3)),
        origin: PlaceId(1),
        destination: PlaceId(2),
        estimated_seconds: 30,
        path: Vec::new(),
        route_plan: RoutePlan::empty(),
        confidence_percent: 80,
        source_observed_at: 10,
    });

    assert_eq!(query.target(), ActorAddress::navigation_app());
    assert_eq!(response.target(), ActorAddress::person(PersonId(3)));
    assert_eq!(query.target_class(), ActorClass::NavigationApp);
    assert_eq!(response.target_class(), ActorClass::Person);

    let player_response = SimulationPacket::NavigationPacket(NavigationPacket {
        requester: NavigationRequester::Player(PlayerId(0)),
        origin: PlaceId(1),
        destination: PlaceId(2),
        estimated_seconds: 30,
        path: Vec::new(),
        route_plan: RoutePlan::empty(),
        confidence_percent: 80,
        source_observed_at: 10,
    });
    assert_eq!(player_response.target(), ActorAddress::player(PlayerId(0)));
    assert_eq!(player_response.target_class(), ActorClass::Player);
}

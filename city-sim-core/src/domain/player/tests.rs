use super::*;

#[test]
fn player_builds_navigation_message_without_mutating_world() {
    let player = Player::new(PlayerId(0), "Mayor");

    let packet = player.ask_navigation(11, PlaceId(1), PlaceId(2));

    assert_eq!(packet.created_at, 11);
    assert_eq!(packet.deliver_at, 11);
    assert!(matches!(
        packet.payload,
        SimulationPacket::NavigationQuery(NavigationQuery {
            requester: NavigationRequester::Player(PlayerId(0)),
            origin: PlaceId(1),
            destination: PlaceId(2),
        })
    ));
}

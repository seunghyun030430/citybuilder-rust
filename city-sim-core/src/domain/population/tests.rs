use super::*;

#[test]
fn person_builds_navigation_message_without_mutating_world() {
    let person = Person::new(PersonId(7), "Min", PlaceId(1), PlaceId(2));

    let packet = person.ask_navigation(11, PlaceId(1), PlaceId(2));

    assert_eq!(packet.created_at, 11);
    assert_eq!(packet.deliver_at, 11);
    assert!(matches!(
        packet.payload,
        SimulationPacket::NavigationQuery(NavigationQuery {
            requester: NavigationRequester::Person(PersonId(7)),
            origin: PlaceId(1),
            destination: PlaceId(2),
        })
    ));
}

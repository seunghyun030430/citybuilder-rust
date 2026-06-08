use crate::packets::{AgentAction, NavigationQuery};
use crate::world::{Location, Person, PersonIntent};
use time::Tick;

#[derive(Debug, Copy, Clone)]
pub struct LocalPerception {
    pub current_location: Location,
}

#[derive(Debug, Clone)]
pub struct PersonPerceptionFrame {
    pub tick: Tick,
    pub self_id: crate::world::PersonId,
    pub local: LocalPerception,
    pub intent: PersonIntent,
    pub latest_navigation: Option<crate::packets::NavigationPacket>,
}

pub struct PersonBrain;

impl PersonBrain {
    pub fn build_frame(person: &Person, tick: Tick) -> PersonPerceptionFrame {
        PersonPerceptionFrame {
            tick,
            self_id: person.id,
            local: LocalPerception {
                current_location: person.location,
            },
            intent: person.intent.clone(),
            latest_navigation: person.applications.navigation.last().copied(),
        }
    }

    pub fn decide(
        frame: &PersonPerceptionFrame,
        home: crate::world::PlaceId,
        work: crate::world::PlaceId,
    ) -> Vec<AgentAction> {
        if frame.tick == 0 {
            return Vec::new();
        }

        match (&frame.intent, frame.local.current_location) {
            (PersonIntent::Idle, Location::AtPlace(place)) if place == home => {
                if let Some(packet) = frame.latest_navigation {
                    if packet.destination == work {
                        return vec![AgentAction::StartCommute {
                            person: frame.self_id,
                            destination: work,
                            eta_seconds: packet.estimated_seconds,
                        }];
                    }
                }

                vec![AgentAction::AskNavigation(NavigationQuery {
                    requester: frame.self_id,
                    origin: home,
                    destination: work,
                })]
            }
            (PersonIntent::WaitingForNavigation { destination }, _) => {
                if let Some(packet) = frame.latest_navigation {
                    if packet.destination == *destination {
                        return vec![AgentAction::StartCommute {
                            person: frame.self_id,
                            destination: *destination,
                            eta_seconds: packet.estimated_seconds,
                        }];
                    }
                }
                Vec::new()
            }
            _ => Vec::new(),
        }
    }
}

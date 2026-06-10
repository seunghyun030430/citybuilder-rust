use crate::world::{PersonId, PlaceId};
use packet::RoutedPacket;
use time::Tick;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum ActorClass {
    Person,
    NavigationApp,
    EconomySystem,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct ActorAddress {
    pub class: ActorClass,
    pub instance: usize,
}

impl ActorAddress {
    pub fn person(id: PersonId) -> Self {
        Self {
            class: ActorClass::Person,
            instance: id.0,
        }
    }

    pub fn navigation_app() -> Self {
        Self {
            class: ActorClass::NavigationApp,
            instance: 0,
        }
    }

    pub fn economy_system() -> Self {
        Self {
            class: ActorClass::EconomySystem,
            instance: 0,
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct NavigationQuery {
    pub requester: PersonId,
    pub origin: PlaceId,
    pub destination: PlaceId,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct NavigationPacket {
    pub requester: PersonId,
    pub origin: PlaceId,
    pub destination: PlaceId,
    pub estimated_seconds: u32,
    pub confidence_percent: u8,
    pub source_observed_at: Tick,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum EconomyPacket {
    PayRentDue {
        lease: crate::world::LeaseId,
    },
    PayWageDue {
        employment: crate::world::EmploymentId,
    },
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum SimulationPacket {
    NavigationQuery(NavigationQuery),
    NavigationPacket(NavigationPacket),
    Economy(EconomyPacket),
}

impl SimulationPacket {
    pub fn target(&self) -> ActorAddress {
        match *self {
            SimulationPacket::NavigationQuery(_) => ActorAddress::navigation_app(),
            SimulationPacket::NavigationPacket(packet) => ActorAddress::person(packet.requester),
            SimulationPacket::Economy(_) => ActorAddress::economy_system(),
        }
    }
}

impl RoutedPacket<ActorClass> for SimulationPacket {
    fn target_class(&self) -> ActorClass {
        self.target().class
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum AgentAction {
    AskNavigation(NavigationQuery),
    StartCommute {
        person: PersonId,
        destination: PlaceId,
        eta_seconds: u32,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simulation_packets_declare_their_target_actor_class() {
        let query = SimulationPacket::NavigationQuery(NavigationQuery {
            requester: PersonId(3),
            origin: PlaceId(1),
            destination: PlaceId(2),
        });
        let response = SimulationPacket::NavigationPacket(NavigationPacket {
            requester: PersonId(3),
            origin: PlaceId(1),
            destination: PlaceId(2),
            estimated_seconds: 30,
            confidence_percent: 80,
            source_observed_at: 10,
        });

        assert_eq!(query.target(), ActorAddress::navigation_app());
        assert_eq!(response.target(), ActorAddress::person(PersonId(3)));
        assert_eq!(query.target_class(), ActorClass::NavigationApp);
        assert_eq!(response.target_class(), ActorClass::Person);
    }
}

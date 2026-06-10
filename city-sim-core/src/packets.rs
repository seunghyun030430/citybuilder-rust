use crate::world::{MapPosition, PersonId, PlaceId, PlayerId, RoadNodeId};
use packet::RoutedPacket;
use time::Tick;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub enum ActorClass {
    Person,
    Player,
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

    pub fn player(id: PlayerId) -> Self {
        Self {
            class: ActorClass::Player,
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
pub enum NavigationRequester {
    Person(PersonId),
    Player(PlayerId),
}

impl NavigationRequester {
    pub fn address(self) -> ActorAddress {
        match self {
            Self::Person(id) => ActorAddress::person(id),
            Self::Player(id) => ActorAddress::player(id),
        }
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct NavigationQuery {
    pub requester: NavigationRequester,
    pub origin: PlaceId,
    pub destination: PlaceId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NavigationPacket {
    pub requester: NavigationRequester,
    pub origin: PlaceId,
    pub destination: PlaceId,
    pub estimated_seconds: u32,
    pub path: Vec<MapPosition>,
    pub route_plan: RoutePlan,
    pub confidence_percent: u8,
    pub source_observed_at: Tick,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoutePlan {
    pub node_ids: Vec<RoadNodeId>,
    pub exit_lanes: Vec<u8>,
    pub cost_seconds: u32,
    pub initial_lane_index: Option<u8>,
}

impl RoutePlan {
    pub fn empty() -> Self {
        Self {
            node_ids: Vec::new(),
            exit_lanes: Vec::new(),
            cost_seconds: u32::MAX,
            initial_lane_index: None,
        }
    }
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

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SimulationPacket {
    NavigationQuery(NavigationQuery),
    NavigationPacket(NavigationPacket),
    Economy(EconomyPacket),
}

impl SimulationPacket {
    pub fn target(&self) -> ActorAddress {
        match self {
            SimulationPacket::NavigationQuery(_) => ActorAddress::navigation_app(),
            SimulationPacket::NavigationPacket(packet) => packet.requester.address(),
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
mod tests;

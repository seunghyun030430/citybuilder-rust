use crate::world::{PersonId, PlaceId};
use time::Tick;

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
pub enum ApplicationQuery {
    Navigation(NavigationQuery),
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ApplicationResponse {
    Navigation(NavigationPacket),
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

use crate::domain::land_use::PlaceId;
use crate::packets::{NavigationPacket, NavigationQuery, NavigationRequester, SimulationPacket};
use packet::{Packet, Priority};
use time::Tick;

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
pub struct PlayerId(pub usize);

#[derive(Debug, Clone)]
pub struct Player {
    pub id: PlayerId,
    pub name: String,
    pub applications: PlayerApplications,
}

impl Player {
    pub fn new(id: PlayerId, name: impl Into<String>) -> Self {
        Self {
            id,
            name: name.into(),
            applications: PlayerApplications::new(),
        }
    }

    pub fn ask_navigation(
        &self,
        tick: Tick,
        origin: PlaceId,
        destination: PlaceId,
    ) -> Packet<SimulationPacket> {
        Packet::new(
            tick,
            tick,
            Priority::Normal,
            SimulationPacket::NavigationQuery(NavigationQuery {
                requester: NavigationRequester::Player(self.id),
                origin,
                destination,
            }),
        )
    }
}

#[derive(Debug, Clone)]
pub struct PlayerApplications {
    pub navigation: PlayerNavigationApp,
}

impl PlayerApplications {
    pub fn new() -> Self {
        Self {
            navigation: PlayerNavigationApp::new(),
        }
    }
}

impl Default for PlayerApplications {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub struct PlayerNavigationApp {
    pub responses: Vec<NavigationPacket>,
}

impl PlayerNavigationApp {
    pub fn new() -> Self {
        Self {
            responses: Vec::new(),
        }
    }
}

impl Default for PlayerNavigationApp {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests;

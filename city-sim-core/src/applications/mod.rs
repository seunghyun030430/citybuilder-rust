mod navigation;

use crate::observer::Observation;
use crate::packets::{NavigationRequester, SimulationPacket};
use crate::world::World;
use packet::{Packet, PacketHandler};
use time::Tick;

pub use navigation::{NavigationMap, NavigationRoute, NavigationSystem};

pub struct SimulationPacketContext<'a> {
    pub world: &'a mut World,
    pub observation: &'a Observation,
}

pub enum SimulationPacketHandler {
    Navigation(NavigationSystem),
    ApplicationMailbox(ApplicationMailboxSystem),
}

impl SimulationPacketHandler {
    pub fn navigation(world: &World) -> Self {
        Self::Navigation(NavigationSystem::from_world(world))
    }

    pub fn application_mailbox() -> Self {
        Self::ApplicationMailbox(ApplicationMailboxSystem)
    }
}

impl<'a> PacketHandler<SimulationPacketContext<'a>, SimulationPacket> for SimulationPacketHandler {
    fn handle(
        &mut self,
        tick: Tick,
        context: &mut SimulationPacketContext<'a>,
        packet: &Packet<SimulationPacket>,
    ) -> Option<Vec<Packet<SimulationPacket>>> {
        match self {
            SimulationPacketHandler::Navigation(system) => system.handle(tick, context, packet),
            SimulationPacketHandler::ApplicationMailbox(system) => {
                system.handle(tick, context, packet)
            }
        }
    }
}

pub struct ApplicationMailboxSystem;

impl<'a> PacketHandler<SimulationPacketContext<'a>, SimulationPacket> for ApplicationMailboxSystem {
    fn handle(
        &mut self,
        _tick: Tick,
        context: &mut SimulationPacketContext<'a>,
        packet: &Packet<SimulationPacket>,
    ) -> Option<Vec<Packet<SimulationPacket>>> {
        let SimulationPacket::NavigationPacket(nav) = &packet.payload else {
            return None;
        };

        match nav.requester {
            NavigationRequester::Person(person_id) => {
                let person = context.world.person_mut(person_id);
                person.applications.navigation.push(nav.clone());
            }
            NavigationRequester::Player(player_id) => {
                let player = context.world.player_mut(player_id);
                player.applications.navigation.responses.push(nav.clone());
            }
        }
        Some(Vec::new())
    }
}

#[cfg(test)]
mod tests;

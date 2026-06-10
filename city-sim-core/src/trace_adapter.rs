use sim_trace_core::{PacketObject, PacketQueue, QueueSnapshot};

use crate::packets::{
    ActorAddress, ActorClass, AgentAction, EconomyPacket, NavigationRequester, SimulationPacket,
};
use crate::world::{PersonId, PlaceId};
use packet::Packet;

pub const PACKET_QUEUE: &str = "PacketQueue";

pub fn queue_snapshot(packets: &[Packet<SimulationPacket>]) -> QueueSnapshot {
    QueueSnapshot {
        queues: vec![PacketQueue::new(
            PACKET_QUEUE,
            packets.iter().map(packet_object).collect(),
        )],
    }
}

pub fn packet_object(packet: &Packet<SimulationPacket>) -> PacketObject {
    match &packet.payload {
        SimulationPacket::NavigationQuery(query) => PacketObject::new(
            format!(
                "navigation-query:{}:{}:{}",
                requester(query.requester),
                place(query.origin),
                place(query.destination)
            ),
            "navigation-query",
            "NavigationQuery",
            describe_packet(packet),
            packet.created_at,
            Some(packet.deliver_at),
        ),
        SimulationPacket::NavigationPacket(response) => PacketObject::new(
            format!(
                "navigation-packet:{}:{}:{}",
                requester(response.requester),
                place(response.origin),
                place(response.destination)
            ),
            "navigation-packet",
            "NavigationPacket",
            describe_packet(packet),
            packet.created_at,
            Some(packet.deliver_at),
        ),
        SimulationPacket::Economy(economy) => PacketObject::new(
            economy_packet_key(*economy),
            "economy-packet",
            "EconomyPacket",
            describe_packet(packet),
            packet.created_at,
            Some(packet.deliver_at),
        ),
    }
}

pub fn describe_packet(packet: &Packet<SimulationPacket>) -> String {
    let target = describe_actor_address(packet.payload.target());
    match &packet.payload {
        SimulationPacket::NavigationQuery(query) => format!(
            "NavigationQuery target={} requester={} origin={} destination={} created={} deliver={}",
            target,
            requester(query.requester),
            place(query.origin),
            place(query.destination),
            packet.created_at,
            packet.deliver_at
        ),
        SimulationPacket::NavigationPacket(response) => format!(
            "NavigationPacket target={} requester={} eta={}s confidence={} observed={} deliver={}",
            target,
            requester(response.requester),
            response.estimated_seconds,
            response.confidence_percent,
            response.source_observed_at,
            packet.deliver_at
        ),
        SimulationPacket::Economy(EconomyPacket::PayRentDue { lease }) => {
            format!(
                "PayRentDue target={} lease={} deliver={}",
                target, lease.0, packet.deliver_at
            )
        }
        SimulationPacket::Economy(EconomyPacket::PayWageDue { employment }) => {
            format!(
                "PayWageDue target={} employment={} deliver={}",
                target, employment.0, packet.deliver_at
            )
        }
    }
}

pub fn describe_action(action: &AgentAction) -> String {
    match *action {
        AgentAction::AskNavigation(query) => format!(
            "AskNavigation requester={} origin={} destination={}",
            requester(query.requester),
            place(query.origin),
            place(query.destination)
        ),
        AgentAction::StartCommute {
            person,
            destination,
            eta_seconds,
        } => format!(
            "StartCommute person={} destination={} eta={}s",
            id(person),
            place(destination),
            eta_seconds
        ),
    }
}

fn economy_packet_key(packet: EconomyPacket) -> String {
    match packet {
        EconomyPacket::PayRentDue { lease } => format!("pay-rent-due:{}", lease.0),
        EconomyPacket::PayWageDue { employment } => format!("pay-wage-due:{}", employment.0),
    }
}

pub fn describe_actor_class(class: ActorClass) -> &'static str {
    match class {
        ActorClass::Person => "Person",
        ActorClass::Player => "Player",
        ActorClass::NavigationApp => "NavigationApp",
        ActorClass::EconomySystem => "EconomySystem",
    }
}

fn describe_actor_address(address: ActorAddress) -> String {
    format!(
        "{}#{}",
        describe_actor_class(address.class),
        address.instance
    )
}

fn id(id: PersonId) -> usize {
    id.0
}

fn requester(requester: NavigationRequester) -> String {
    match requester {
        NavigationRequester::Person(id) => format!("person:{}", id.0),
        NavigationRequester::Player(id) => format!("player:{}", id.0),
    }
}

fn place(id: PlaceId) -> usize {
    id.0
}

use sim_trace_core::{PacketObject, PacketQueue, QueueSnapshot};

use crate::packets::{AgentAction, ApplicationQuery, ApplicationResponse};
use crate::world::{PersonId, PlaceId};
use packet::Packet;

pub const QUERY_QUEUE: &str = "QueryQueue";
pub const RESPONSE_QUEUE: &str = "ResponseQueue";

pub fn queue_snapshot(
    query_packets: &[Packet<ApplicationQuery>],
    response_packets: &[Packet<ApplicationResponse>],
) -> QueueSnapshot {
    QueueSnapshot {
        queues: vec![
            PacketQueue::new(
                QUERY_QUEUE,
                query_packets.iter().map(query_object).collect(),
            ),
            PacketQueue::new(
                RESPONSE_QUEUE,
                response_packets.iter().map(response_object).collect(),
            ),
        ],
    }
}

pub fn query_object(packet: &Packet<ApplicationQuery>) -> PacketObject {
    match packet.payload {
        ApplicationQuery::Navigation(query) => PacketObject::new(
            format!(
                "navigation-query:{}:{}:{}",
                id(query.requester),
                place(query.origin),
                place(query.destination)
            ),
            "navigation-query",
            "NavigationQuery",
            describe_query(packet),
            packet.created_at,
            Some(packet.deliver_at),
        ),
    }
}

pub fn response_object(packet: &Packet<ApplicationResponse>) -> PacketObject {
    match packet.payload {
        ApplicationResponse::Navigation(response) => PacketObject::new(
            format!(
                "navigation-response:{}:{}:{}",
                id(response.requester),
                place(response.origin),
                place(response.destination)
            ),
            "navigation-response",
            "NavigationPacket",
            describe_response(packet),
            packet.created_at,
            Some(packet.deliver_at),
        ),
    }
}

pub fn describe_query(packet: &Packet<ApplicationQuery>) -> String {
    match packet.payload {
        ApplicationQuery::Navigation(query) => format!(
            "NavigationQuery person={} origin={} destination={} created={} deliver={}",
            id(query.requester),
            place(query.origin),
            place(query.destination),
            packet.created_at,
            packet.deliver_at
        ),
    }
}

pub fn describe_response(packet: &Packet<ApplicationResponse>) -> String {
    match packet.payload {
        ApplicationResponse::Navigation(response) => format!(
            "NavigationPacket person={} eta={}s confidence={} observed={} deliver={}",
            id(response.requester),
            response.estimated_seconds,
            response.confidence_percent,
            response.source_observed_at,
            packet.deliver_at
        ),
    }
}

pub fn describe_action(action: &AgentAction) -> String {
    match *action {
        AgentAction::AskNavigation(query) => format!(
            "AskNavigation person={} origin={} destination={}",
            id(query.requester),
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

fn id(id: PersonId) -> usize {
    id.0
}

fn place(id: PlaceId) -> usize {
    id.0
}

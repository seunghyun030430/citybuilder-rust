use crate::agent::PersonBrain;
use crate::applications::{SimulationPacketContext, SimulationPacketHandler};
use crate::observer::Observer;
use crate::packets::{ActorClass, AgentAction, SimulationPacket};
use crate::render_snapshot::RenderSnapshot;
use crate::systems::trips::{complete_due_trips, TripCompletion};
use crate::trace_adapter::{
    describe_action, describe_actor_class, describe_packet, queue_snapshot,
};
use crate::world::{Location, PersonIntent, World};
use packet::{HandledPacket, PacketRuntime};
use sim_trace_core::{TickTrace, TraceEvent};
use time::{Tick, Time};

pub struct SimulationEngine {
    pub world: World,
    pub time: Time,
    packets: PacketRuntime<ActorClass, SimulationPacketHandler, SimulationPacket>,
}

impl SimulationEngine {
    pub fn new(world: World) -> Self {
        let mut packets = PacketRuntime::new();
        packets.register(
            ActorClass::NavigationApp,
            SimulationPacketHandler::navigation(&world),
        );
        packets.register(
            ActorClass::Person,
            SimulationPacketHandler::application_mailbox(),
        );

        Self {
            world,
            time: Time::new(),
            packets,
        }
    }

    pub fn tick(&mut self) {
        let _ = self.tick_with_trace();
    }

    pub fn tick_with_trace(&mut self) -> TickTrace {
        let mut events = Vec::new();
        let tick = self.time.current_tick();
        let completed_trips = complete_due_trips(&mut self.world, tick);
        self.record_completed_trips(tick, completed_trips, &mut events);

        let observation = Observer::observe(&self.world, tick);
        events.push(TraceEvent::new(
            tick,
            "observe",
            "World",
            "Observer",
            "city observation",
            format!(
                "traffic observed at tick {}, average speed {:.1} m/s",
                observation.traffic.observed_at, observation.traffic.average_speed_mps
            ),
            self.queue_snapshot(),
        ));

        let handled = {
            let mut context = SimulationPacketContext {
                world: &mut self.world,
                observation: &observation,
            };
            self.packets.process_due(tick, &mut context)
        };
        self.record_handled_packets(tick, handled, &mut events);

        let mut actions = Vec::new();
        for person in &self.world.persons {
            let frame = PersonBrain::build_frame(person, tick);
            let person_actions = PersonBrain::decide(&frame, person.home, person.work);
            if person_actions.is_empty() {
                events.push(TraceEvent::new(
                    tick,
                    "decide",
                    "ApplicationMailbox",
                    "Agent",
                    format!("person {} holds", person.id.0),
                    format!("intent remains {:?}", person.intent),
                    self.queue_snapshot(),
                ));
            }
            for action in &person_actions {
                events.push(TraceEvent::new(
                    tick,
                    "decide",
                    "Agent",
                    "Commit",
                    "agent action",
                    describe_action(action),
                    self.queue_snapshot(),
                ));
            }
            actions.extend(person_actions);
        }

        let committed = self.commit(tick, actions);
        for action in committed {
            events.push(TraceEvent::new(
                tick,
                "commit",
                "Commit",
                "World",
                "world mutation",
                describe_action(&action),
                self.queue_snapshot(),
            ));
        }
        self.time.advance_tick();
        TickTrace { tick, events }
    }

    pub fn pending_query_count(&self) -> usize {
        self.packets
            .packets()
            .iter()
            .filter(|packet| matches!(packet.payload, SimulationPacket::NavigationQuery(_)))
            .count()
    }

    pub fn pending_response_count(&self) -> usize {
        self.packets
            .packets()
            .iter()
            .filter(|packet| matches!(packet.payload, SimulationPacket::NavigationPacket(_)))
            .count()
    }

    pub fn render_snapshot(&self) -> RenderSnapshot {
        RenderSnapshot::from_world(
            &self.world,
            self.time.current_tick(),
            self.pending_query_count(),
            self.pending_response_count(),
        )
    }

    fn record_handled_packets(
        &self,
        tick: Tick,
        handled: Vec<HandledPacket<ActorClass, SimulationPacket>>,
        events: &mut Vec<TraceEvent>,
    ) {
        for item in handled {
            events.push(TraceEvent::new(
                tick,
                "packet-handle",
                "PacketQueue",
                describe_actor_class(item.target_class),
                "handle packet",
                describe_packet(&item.packet),
                self.queue_snapshot(),
            ));
            for emitted in item.emitted {
                events.push(TraceEvent::new(
                    tick,
                    "packet-emit",
                    "Handler",
                    "PacketQueue",
                    "emit packet",
                    describe_packet(&emitted),
                    self.queue_snapshot(),
                ));
            }
        }
    }

    fn record_completed_trips(
        &mut self,
        tick: Tick,
        completed: Vec<TripCompletion>,
        events: &mut Vec<TraceEvent>,
    ) {
        for completion in completed {
            self.world.log(
                tick,
                format!(
                    "person {:?} arrived at place {:?}",
                    completion.person, completion.destination
                ),
            );
            events.push(TraceEvent::new(
                tick,
                "system",
                "TripSystem",
                "World",
                "complete trip",
                format!(
                    "person={} arrived destination={}",
                    completion.person.0, completion.destination.0
                ),
                self.queue_snapshot(),
            ));
        }
    }

    fn commit(&mut self, tick: Tick, actions: Vec<AgentAction>) -> Vec<AgentAction> {
        for action in &actions {
            match action {
                AgentAction::AskNavigation(query) => {
                    let packet = self.world.persons[query.requester.0].ask_navigation(
                        tick,
                        query.origin,
                        query.destination,
                    );
                    let person = self.world.person_mut(query.requester);
                    person.intent = PersonIntent::WaitingForNavigation {
                        destination: query.destination,
                    };

                    self.packets.send(packet);
                    self.world.log(
                        tick,
                        format!("person {:?} asked navigation app", query.requester),
                    );
                }
                AgentAction::StartCommute {
                    person,
                    destination,
                    eta_seconds,
                } => {
                    let origin = match self.world.persons[person.0].location {
                        Location::AtPlace(place) => place,
                        Location::OnTrip { from, .. } => from,
                    };
                    let actor = self.world.person_mut(*person);
                    actor.location = Location::OnTrip {
                        from: origin,
                        to: *destination,
                        started_at: tick,
                        eta_seconds: *eta_seconds,
                    };
                    actor.intent = PersonIntent::Commuting {
                        destination: *destination,
                        eta_seconds: *eta_seconds,
                    };
                    self.world.log(
                        tick,
                        format!(
                            "person {:?} started commute with eta {}s",
                            person, eta_seconds
                        ),
                    );
                }
            }
        }
        actions
    }

    fn queue_snapshot(&self) -> sim_trace_core::QueueSnapshot {
        queue_snapshot(self.packets.packets())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trace_adapter::PACKET_QUEUE;
    use crate::world::PersonIntent;
    use packet::{Packet, Priority};

    #[test]
    fn application_packet_arrives_before_the_next_decision_that_uses_it() {
        let mut engine = SimulationEngine::new(World::tiny_commute_city());

        engine.tick();
        assert!(matches!(engine.world.persons[0].intent, PersonIntent::Idle));

        engine.tick();
        assert!(matches!(
            engine.world.persons[0].intent,
            PersonIntent::WaitingForNavigation { .. }
        ));
        assert_eq!(engine.pending_query_count(), 1);

        engine.tick();
        assert_eq!(engine.pending_query_count(), 0);
        assert_eq!(engine.pending_response_count(), 1);
        assert!(matches!(
            engine.world.persons[0].intent,
            PersonIntent::WaitingForNavigation { .. }
        ));

        engine.tick();
        assert_eq!(engine.pending_response_count(), 0);
        assert!(matches!(
            engine.world.persons[0].intent,
            PersonIntent::Commuting { .. }
        ));
    }

    #[test]
    fn due_queries_are_processed_to_a_barrier_before_decisions() {
        let mut engine = SimulationEngine::new(World::tiny_commute_city());
        engine.time.set_current_tick(10);

        let person = engine.world.persons[0].id;
        let home = engine.world.persons[0].home;
        let work = engine.world.persons[0].work;
        engine.world.persons[0].intent = PersonIntent::WaitingForNavigation { destination: work };
        engine.packets.send(Packet::new(
            9,
            10,
            Priority::Normal,
            SimulationPacket::NavigationQuery(crate::packets::NavigationQuery {
                requester: person,
                origin: home,
                destination: work,
            }),
        ));

        engine.tick();

        assert_eq!(engine.pending_query_count(), 0);
        assert_eq!(engine.pending_response_count(), 1);
    }

    #[test]
    fn trace_events_are_domain_agnostic_queue_snapshots() {
        let mut engine = SimulationEngine::new(World::tiny_commute_city());

        let tick = engine.tick_with_trace();

        assert!(tick
            .events
            .iter()
            .all(|event| { event.queues.iter().any(|queue| queue.name == PACKET_QUEUE) }));
    }

    #[test]
    fn render_snapshot_exposes_renderer_boundary_without_world_access() {
        let mut engine = SimulationEngine::new(World::tiny_commute_city());
        engine.tick();

        let snapshot = engine.render_snapshot();

        assert_eq!(snapshot.tick, engine.time.current_tick());
        assert_eq!(snapshot.places.len(), 2);
        assert!(!snapshot.road_nodes.is_empty());
        assert!(!snapshot.road_edges.is_empty());
        assert_eq!(snapshot.persons.len(), 1);
        assert_eq!(
            snapshot.queues.pending_queries,
            engine.pending_query_count()
        );
        assert_eq!(
            snapshot.queues.pending_responses,
            engine.pending_response_count()
        );
        assert_eq!(snapshot.persons[0].person_id, engine.world.persons[0].id);
        assert_eq!(snapshot.places[0].place_id, engine.world.places[0].id);
        assert_eq!(
            snapshot.places[0].position,
            engine
                .world
                .place_position(engine.world.places[0].id)
                .into()
        );
    }

    #[test]
    fn start_commute_action_records_trip_timing() {
        let mut engine = SimulationEngine::new(World::tiny_commute_city());
        engine.time.set_current_tick(20);

        let person = engine.world.persons[0].id;
        let work = engine.world.persons[0].work;
        engine.commit(
            20,
            vec![AgentAction::StartCommute {
                person,
                destination: work,
                eta_seconds: 3,
            }],
        );

        assert!(matches!(
            engine.world.persons[0].location,
            Location::OnTrip {
                to,
                started_at: 20,
                eta_seconds: 3,
                ..
            } if to == work
        ));
    }
}

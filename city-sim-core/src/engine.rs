use crate::agent::PersonBrain;
use crate::applications::{ApplicationContext, ApplicationSystem};
use crate::observer::Observer;
use crate::packets::{AgentAction, ApplicationQuery, ApplicationResponse};
use crate::render_snapshot::RenderSnapshot;
use crate::trace_adapter::{describe_action, describe_query, describe_response, queue_snapshot};
use crate::world::{Location, PersonIntent, World};
use packet::{DeliveredPacket, Packet, PacketRuntime, Priority, ProcessedPacket};
use sim_trace_core::{TickTrace, TraceEvent};
use time::{Tick, Time};

pub struct SimulationEngine {
    pub world: World,
    pub time: Time,
    packets: PacketRuntime<ApplicationSystem, ApplicationQuery, ApplicationResponse>,
}

impl SimulationEngine {
    pub fn new(world: World) -> Self {
        let mut packets = PacketRuntime::new();
        packets.register(ApplicationSystem::navigation());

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

        let processed = {
            let context = ApplicationContext {
                world: &self.world,
                observation: &observation,
            };
            self.packets.process_due_queries(tick, &context)
        };
        self.record_processed_packets(tick, processed, &mut events);

        let delivered = self.deliver_due_responses();
        self.record_delivered_packets(tick, delivered, &mut events);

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
        self.packets.pending_query_count()
    }

    pub fn pending_response_count(&self) -> usize {
        self.packets.pending_response_count()
    }

    pub fn render_snapshot(&self) -> RenderSnapshot {
        RenderSnapshot::from_world(
            &self.world,
            self.time.current_tick(),
            self.pending_query_count(),
            self.pending_response_count(),
        )
    }

    fn deliver_due_responses(&mut self) -> Vec<DeliveredPacket<ApplicationResponse>> {
        let tick = self.time.current_tick();
        let delivered = self.packets.drain_due_responses(tick);
        for packet in &delivered {
            match packet.response.payload {
                ApplicationResponse::Navigation(nav) => {
                    let person = self.world.person_mut(nav.requester);
                    person.applications.navigation.push(nav);
                }
            }
        }
        delivered
    }

    fn record_processed_packets(
        &self,
        tick: Tick,
        processed: Vec<ProcessedPacket<ApplicationQuery, ApplicationResponse>>,
        events: &mut Vec<TraceEvent>,
    ) {
        for item in processed {
            events.push(TraceEvent::new(
                tick,
                "application-process",
                "QueryQueue",
                "Applications",
                "process query",
                describe_query(&item.query),
                self.queue_snapshot(),
            ));
            events.push(TraceEvent::new(
                tick,
                "application-response",
                "Applications",
                "ResponseQueue",
                "schedule response",
                describe_response(&item.response),
                self.queue_snapshot(),
            ));
        }
    }

    fn record_delivered_packets(
        &self,
        tick: Tick,
        delivered: Vec<DeliveredPacket<ApplicationResponse>>,
        events: &mut Vec<TraceEvent>,
    ) {
        for packet in delivered {
            events.push(TraceEvent::new(
                tick,
                "deliver",
                "ResponseQueue",
                "ApplicationMailbox",
                "deliver application packet",
                describe_response(&packet.response),
                self.queue_snapshot(),
            ));
        }
    }

    fn commit(&mut self, tick: Tick, actions: Vec<AgentAction>) -> Vec<AgentAction> {
        for action in &actions {
            match action {
                AgentAction::AskNavigation(query) => {
                    let person = self.world.person_mut(query.requester);
                    person.intent = PersonIntent::WaitingForNavigation {
                        destination: query.destination,
                    };

                    self.packets.send_query(Packet::new(
                        tick,
                        tick,
                        Priority::Normal,
                        ApplicationQuery::Navigation(*query),
                    ));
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
        queue_snapshot(
            self.packets.query_packets(),
            self.packets.response_packets(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trace_adapter::{QUERY_QUEUE, RESPONSE_QUEUE};
    use crate::world::PersonIntent;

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
        engine.packets.send_query(Packet::new(
            9,
            10,
            Priority::Normal,
            ApplicationQuery::Navigation(crate::packets::NavigationQuery {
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

        assert!(tick.events.iter().all(|event| {
            event.queues.iter().any(|queue| queue.name == QUERY_QUEUE)
                && event
                    .queues
                    .iter()
                    .any(|queue| queue.name == RESPONSE_QUEUE)
        }));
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
}

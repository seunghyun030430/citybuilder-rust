pub use time::Tick;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Priority {
    Background,
    Normal,
    Urgent,
}

#[derive(Debug, Clone)]
pub struct Packet<T> {
    pub created_at: Tick,
    pub deliver_at: Tick,
    pub priority: Priority,
    pub payload: T,
}

impl<T> Packet<T> {
    pub fn new(created_at: Tick, deliver_at: Tick, priority: Priority, payload: T) -> Self {
        Self {
            created_at,
            deliver_at,
            priority,
            payload,
        }
    }

    pub fn is_due(&self, tick: Tick) -> bool {
        self.deliver_at <= tick
    }
}

pub trait PacketSystem<Context, Query, Response> {
    fn process(
        &mut self,
        tick: Tick,
        context: &Context,
        query: &Packet<Query>,
    ) -> Option<Packet<Response>>;
}

#[derive(Debug, Clone)]
pub struct ProcessedPacket<Query, Response> {
    pub query: Packet<Query>,
    pub response: Packet<Response>,
}

#[derive(Debug, Clone)]
pub struct DeliveredPacket<Response> {
    pub response: Packet<Response>,
}

#[derive(Debug, Clone)]
pub struct PacketRuntime<System, Query, Response> {
    systems: Vec<System>,
    queries: Vec<Packet<Query>>,
    responses: Vec<Packet<Response>>,
}

impl<System, Query, Response> PacketRuntime<System, Query, Response> {
    pub fn new() -> Self {
        Self {
            systems: Vec::new(),
            queries: Vec::new(),
            responses: Vec::new(),
        }
    }

    pub fn register(&mut self, system: System) {
        self.systems.push(system);
    }

    pub fn send_query(&mut self, packet: Packet<Query>) {
        self.queries.push(packet);
    }

    pub fn pending_query_count(&self) -> usize {
        self.queries.len()
    }

    pub fn pending_response_count(&self) -> usize {
        self.responses.len()
    }

    pub fn query_packets(&self) -> &[Packet<Query>] {
        &self.queries
    }

    pub fn response_packets(&self) -> &[Packet<Response>] {
        &self.responses
    }

    pub fn process_due_queries<Context>(
        &mut self,
        tick: Tick,
        context: &Context,
    ) -> Vec<ProcessedPacket<Query, Response>>
    where
        System: PacketSystem<Context, Query, Response>,
        Query: Clone,
        Response: Clone,
    {
        let mut processed = Vec::new();
        let mut unhandled = Vec::new();
        let mut index = 0;

        while index < self.queries.len() {
            if !self.queries[index].is_due(tick) {
                index += 1;
                continue;
            }

            let query = self.queries.swap_remove(index);
            let mut response = None;
            for system in &mut self.systems {
                if let Some(produced) = system.process(tick, context, &query) {
                    response = Some(produced);
                    break;
                }
            }

            if let Some(response) = response {
                self.responses.push(response.clone());
                processed.push(ProcessedPacket { query, response });
            } else {
                unhandled.push(query);
            }
        }

        self.queries.extend(unhandled);
        processed
    }

    pub fn drain_due_responses(&mut self, tick: Tick) -> Vec<DeliveredPacket<Response>> {
        let mut delivered = Vec::new();
        let mut index = 0;

        while index < self.responses.len() {
            if !self.responses[index].is_due(tick) {
                index += 1;
                continue;
            }

            delivered.push(DeliveredPacket {
                response: self.responses.swap_remove(index),
            });
        }

        delivered
    }
}

impl<System, Query, Response> Default for PacketRuntime<System, Query, Response> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, PartialEq, Eq)]
    enum TestQuery {
        Known(u8),
        Unknown,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    struct TestResponse(u8);

    struct KnownSystem;

    impl PacketSystem<(), TestQuery, TestResponse> for KnownSystem {
        fn process(
            &mut self,
            tick: Tick,
            _context: &(),
            query: &Packet<TestQuery>,
        ) -> Option<Packet<TestResponse>> {
            match query.payload {
                TestQuery::Known(value) => Some(Packet::new(
                    tick,
                    tick + 1,
                    Priority::Normal,
                    TestResponse(value),
                )),
                TestQuery::Unknown => None,
            }
        }
    }

    #[test]
    fn processes_due_queries_into_delayed_responses() {
        let mut runtime = PacketRuntime::<KnownSystem, TestQuery, TestResponse>::new();
        runtime.register(KnownSystem);
        runtime.send_query(Packet::new(0, 2, Priority::Normal, TestQuery::Known(7)));

        assert!(runtime.process_due_queries(1, &()).is_empty());
        assert_eq!(runtime.pending_query_count(), 1);

        let processed = runtime.process_due_queries(2, &());
        assert_eq!(processed.len(), 1);
        assert_eq!(runtime.pending_query_count(), 0);
        assert_eq!(runtime.pending_response_count(), 1);

        assert!(runtime.drain_due_responses(2).is_empty());
        let delivered = runtime.drain_due_responses(3);
        assert_eq!(delivered[0].response.payload, TestResponse(7));
    }

    #[test]
    fn keeps_due_queries_when_no_system_handles_them() {
        let mut runtime = PacketRuntime::<KnownSystem, TestQuery, TestResponse>::new();
        runtime.register(KnownSystem);
        runtime.send_query(Packet::new(0, 0, Priority::Normal, TestQuery::Unknown));

        assert!(runtime.process_due_queries(0, &()).is_empty());
        assert_eq!(runtime.pending_query_count(), 1);
    }
}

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

pub trait PacketHandler<Context, Payload> {
    fn handle(
        &mut self,
        tick: Tick,
        context: &mut Context,
        packet: &Packet<Payload>,
    ) -> Option<Vec<Packet<Payload>>>;
}

pub trait RoutedPacket<Class> {
    fn target_class(&self) -> Class;
}

#[derive(Debug, Clone)]
pub struct HandledPacket<Class, Payload> {
    pub target_class: Class,
    pub packet: Packet<Payload>,
    pub emitted: Vec<Packet<Payload>>,
}

#[derive(Debug, Clone)]
pub struct PacketRuntime<Class, Handler, Payload> {
    handlers: Vec<(Class, Handler)>,
    packets: Vec<Packet<Payload>>,
}

impl<Class, Handler, Payload> PacketRuntime<Class, Handler, Payload> {
    pub fn new() -> Self {
        Self {
            handlers: Vec::new(),
            packets: Vec::new(),
        }
    }

    pub fn register(&mut self, target_class: Class, handler: Handler) {
        self.handlers.push((target_class, handler));
    }

    pub fn send(&mut self, packet: Packet<Payload>) {
        self.packets.push(packet);
    }

    pub fn pending_count(&self) -> usize {
        self.packets.len()
    }

    pub fn packets(&self) -> &[Packet<Payload>] {
        &self.packets
    }

    pub fn process_due<Context>(
        &mut self,
        tick: Tick,
        context: &mut Context,
    ) -> Vec<HandledPacket<Class, Payload>>
    where
        Class: Copy + Eq,
        Handler: PacketHandler<Context, Payload>,
        Payload: RoutedPacket<Class> + Clone,
    {
        let mut handled = Vec::new();
        let mut due_packets = Vec::new();
        let mut unhandled = Vec::new();
        let mut emitted_after_cycle = Vec::new();

        let pending = std::mem::take(&mut self.packets);
        for packet in pending {
            if packet.is_due(tick) {
                due_packets.push(packet);
            } else {
                self.packets.push(packet);
            }
        }

        for packet in due_packets {
            let target_class = packet.payload.target_class();
            let mut emitted = None;
            for (handler_class, handler) in &mut self.handlers {
                if *handler_class != target_class {
                    continue;
                }

                if let Some(produced) = handler.handle(tick, context, &packet) {
                    emitted = Some(produced);
                    break;
                }
            }

            if let Some(produced) = emitted {
                emitted_after_cycle.extend(produced.iter().cloned());
                handled.push(HandledPacket {
                    target_class,
                    packet,
                    emitted: produced,
                });
            } else {
                unhandled.push(packet);
            }
        }

        self.packets.extend(unhandled);
        self.packets.extend(emitted_after_cycle);
        handled
    }
}

impl<Class, Handler, Payload> Default for PacketRuntime<Class, Handler, Payload> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Copy, Clone, PartialEq, Eq)]
    enum TestClass {
        Alpha,
        Beta,
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    enum RoutedTestPayload {
        AlphaPing,
        AlphaPong,
        BetaPing,
        BetaPong,
        UnknownAlpha,
    }

    impl RoutedPacket<TestClass> for RoutedTestPayload {
        fn target_class(&self) -> TestClass {
            match self {
                RoutedTestPayload::AlphaPing
                | RoutedTestPayload::AlphaPong
                | RoutedTestPayload::UnknownAlpha => TestClass::Alpha,
                RoutedTestPayload::BetaPing | RoutedTestPayload::BetaPong => TestClass::Beta,
            }
        }
    }

    struct AlphaOnlyHandler;

    impl PacketHandler<Vec<&'static str>, RoutedTestPayload> for AlphaOnlyHandler {
        fn handle(
            &mut self,
            tick: Tick,
            context: &mut Vec<&'static str>,
            packet: &Packet<RoutedTestPayload>,
        ) -> Option<Vec<Packet<RoutedTestPayload>>> {
            match packet.payload {
                RoutedTestPayload::AlphaPing => {
                    context.push("alpha");
                    Some(vec![Packet::new(
                        tick,
                        tick + 1,
                        Priority::Normal,
                        RoutedTestPayload::AlphaPong,
                    )])
                }
                RoutedTestPayload::AlphaPong => Some(Vec::new()),
                RoutedTestPayload::UnknownAlpha => None,
                _ => panic!("handler received the wrong class"),
            }
        }
    }

    struct BetaOnlyHandler;

    impl PacketHandler<Vec<&'static str>, RoutedTestPayload> for BetaOnlyHandler {
        fn handle(
            &mut self,
            tick: Tick,
            context: &mut Vec<&'static str>,
            packet: &Packet<RoutedTestPayload>,
        ) -> Option<Vec<Packet<RoutedTestPayload>>> {
            match packet.payload {
                RoutedTestPayload::BetaPing => {
                    context.push("beta");
                    Some(vec![Packet::new(
                        tick,
                        tick + 1,
                        Priority::Normal,
                        RoutedTestPayload::BetaPong,
                    )])
                }
                RoutedTestPayload::BetaPong => Some(Vec::new()),
                _ => panic!("handler received the wrong class"),
            }
        }
    }

    enum RoutedTestHandler {
        Alpha(AlphaOnlyHandler),
        Beta(BetaOnlyHandler),
    }

    impl PacketHandler<Vec<&'static str>, RoutedTestPayload> for RoutedTestHandler {
        fn handle(
            &mut self,
            tick: Tick,
            context: &mut Vec<&'static str>,
            packet: &Packet<RoutedTestPayload>,
        ) -> Option<Vec<Packet<RoutedTestPayload>>> {
            match self {
                RoutedTestHandler::Alpha(handler) => handler.handle(tick, context, packet),
                RoutedTestHandler::Beta(handler) => handler.handle(tick, context, packet),
            }
        }
    }

    #[test]
    fn dispatches_only_to_the_target_actor_class() {
        let mut runtime = PacketRuntime::<TestClass, RoutedTestHandler, RoutedTestPayload>::new();
        runtime.register(TestClass::Alpha, RoutedTestHandler::Alpha(AlphaOnlyHandler));
        runtime.register(TestClass::Beta, RoutedTestHandler::Beta(BetaOnlyHandler));
        runtime.send(Packet::new(
            0,
            0,
            Priority::Normal,
            RoutedTestPayload::BetaPing,
        ));
        runtime.send(Packet::new(
            0,
            0,
            Priority::Normal,
            RoutedTestPayload::AlphaPing,
        ));

        let mut context = Vec::new();
        let handled = runtime.process_due(0, &mut context);

        assert_eq!(handled.len(), 2);
        assert_eq!(context, vec!["beta", "alpha"]);
        assert_eq!(runtime.pending_count(), 2);
        assert!(runtime
            .packets()
            .iter()
            .any(|packet| packet.payload == RoutedTestPayload::AlphaPong));
        assert!(runtime
            .packets()
            .iter()
            .any(|packet| packet.payload == RoutedTestPayload::BetaPong));
    }

    #[test]
    fn keeps_unhandled_packets_in_the_queue() {
        let mut runtime = PacketRuntime::<TestClass, RoutedTestHandler, RoutedTestPayload>::new();
        runtime.register(TestClass::Alpha, RoutedTestHandler::Alpha(AlphaOnlyHandler));
        runtime.send(Packet::new(
            0,
            0,
            Priority::Normal,
            RoutedTestPayload::UnknownAlpha,
        ));

        let mut context = Vec::new();
        assert!(runtime.process_due(0, &mut context).is_empty());
        assert_eq!(runtime.pending_count(), 1);
        assert_eq!(
            runtime.packets()[0].payload,
            RoutedTestPayload::UnknownAlpha
        );
    }
}

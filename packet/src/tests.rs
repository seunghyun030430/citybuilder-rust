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

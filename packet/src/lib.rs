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
mod tests;

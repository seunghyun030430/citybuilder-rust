pub type TraceTick = u64;

#[derive(Debug, Clone)]
pub struct PacketObject {
    pub id: String,
    pub kind: String,
    pub label: String,
    pub detail: String,
    pub created_at: TraceTick,
    pub deliver_at: Option<TraceTick>,
}

impl PacketObject {
    pub fn new(
        id: impl Into<String>,
        kind: impl Into<String>,
        label: impl Into<String>,
        detail: impl Into<String>,
        created_at: TraceTick,
        deliver_at: Option<TraceTick>,
    ) -> Self {
        Self {
            id: id.into(),
            kind: kind.into(),
            label: label.into(),
            detail: detail.into(),
            created_at,
            deliver_at,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PacketQueue {
    pub name: String,
    pub packets: Vec<PacketObject>,
}

impl PacketQueue {
    pub fn new(name: impl Into<String>, packets: Vec<PacketObject>) -> Self {
        Self {
            name: name.into(),
            packets,
        }
    }
}

#[derive(Debug, Clone)]
pub struct QueueSnapshot {
    pub queues: Vec<PacketQueue>,
}

impl QueueSnapshot {
    pub fn empty() -> Self {
        Self { queues: Vec::new() }
    }
}

#[derive(Debug, Clone)]
pub struct TraceEvent {
    pub tick: TraceTick,
    pub phase: String,
    pub from: String,
    pub to: String,
    pub label: String,
    pub detail: String,
    pub queues: Vec<PacketQueue>,
}

impl TraceEvent {
    pub fn new(
        tick: TraceTick,
        phase: impl Into<String>,
        from: impl Into<String>,
        to: impl Into<String>,
        label: impl Into<String>,
        detail: impl Into<String>,
        queues: QueueSnapshot,
    ) -> Self {
        Self {
            tick,
            phase: phase.into(),
            from: from.into(),
            to: to.into(),
            label: label.into(),
            detail: detail.into(),
            queues: queues.queues,
        }
    }

    pub fn queue_len(&self, name: &str) -> usize {
        self.queues
            .iter()
            .find(|queue| queue.name == name)
            .map(|queue| queue.packets.len())
            .unwrap_or(0)
    }
}

#[derive(Debug, Clone)]
pub struct TickTrace {
    pub tick: TraceTick,
    pub events: Vec<TraceEvent>,
}

#[derive(Debug, Clone)]
pub struct SimulationTrace {
    pub ticks: Vec<TickTrace>,
}

impl SimulationTrace {
    pub fn to_javascript(&self) -> String {
        format!("window.SIM_TRACE = {};\n", self.to_json())
    }

    pub fn to_json(&self) -> String {
        let ticks = self
            .ticks
            .iter()
            .map(TickTrace::to_json)
            .collect::<Vec<_>>()
            .join(",");
        format!("{{\"schema\":\"sim-trace.v1\",\"ticks\":[{}]}}", ticks)
    }
}

impl TickTrace {
    pub fn to_json(&self) -> String {
        let events = self
            .events
            .iter()
            .map(TraceEvent::to_json)
            .collect::<Vec<_>>()
            .join(",");
        format!("{{\"tick\":{},\"events\":[{}]}}", self.tick, events)
    }
}

impl TraceEvent {
    pub fn to_json(&self) -> String {
        format!(
            "{{\"tick\":{},\"phase\":\"{}\",\"from\":\"{}\",\"to\":\"{}\",\"label\":\"{}\",\"detail\":\"{}\",\"queues\":{}}}",
            self.tick,
            escape_json(&self.phase),
            escape_json(&self.from),
            escape_json(&self.to),
            escape_json(&self.label),
            escape_json(&self.detail),
            queues_json(&self.queues)
        )
    }
}

fn queues_json(queues: &[PacketQueue]) -> String {
    let items = queues
        .iter()
        .map(|queue| {
            format!(
                "{{\"name\":\"{}\",\"packets\":{}}}",
                escape_json(&queue.name),
                packets_json(&queue.packets)
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    format!("[{}]", items)
}

fn packets_json(packets: &[PacketObject]) -> String {
    let items = packets
        .iter()
        .map(PacketObject::to_json)
        .collect::<Vec<_>>()
        .join(",");
    format!("[{}]", items)
}

impl PacketObject {
    fn to_json(&self) -> String {
        let deliver_at = self
            .deliver_at
            .map(|tick| tick.to_string())
            .unwrap_or_else(|| "null".to_owned());
        format!(
            "{{\"id\":\"{}\",\"kind\":\"{}\",\"label\":\"{}\",\"detail\":\"{}\",\"createdAt\":{},\"deliverAt\":{}}}",
            escape_json(&self.id),
            escape_json(&self.kind),
            escape_json(&self.label),
            escape_json(&self.detail),
            self.created_at,
            deliver_at
        )
    }
}

fn escape_json(value: &str) -> String {
    let mut escaped = String::new();
    for character in value.chars() {
        match character {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            _ => escaped.push(character),
        }
    }
    escaped
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serializes_domain_agnostic_packet_trace() {
        let trace = SimulationTrace {
            ticks: vec![TickTrace {
                tick: 7,
                events: vec![TraceEvent::new(
                    7,
                    "process",
                    "QueueA",
                    "Worker",
                    "packet moved",
                    "generic packet",
                    QueueSnapshot {
                        queues: vec![PacketQueue::new(
                            "QueueA",
                            vec![PacketObject::new(
                                "p1",
                                "query",
                                "Query",
                                "detail",
                                6,
                                Some(7),
                            )],
                        )],
                    },
                )],
            }],
        };

        let json = trace.to_json();
        assert!(json.contains("\"schema\":\"sim-trace.v1\""));
        assert!(json.contains("\"QueueA\""));
        assert!(json.contains("\"p1\""));
    }
}

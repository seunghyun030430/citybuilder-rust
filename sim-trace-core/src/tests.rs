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

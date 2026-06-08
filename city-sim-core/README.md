# city-sim-core spike

Minimal Rust sketch for the future native simulation core.

This is intentionally small. It demonstrates the intended shape before porting
the TypeScript simulation:

1. `World` owns the full truth.
2. `Observer` reads global truth and publishes compressed information.
3. `Applications` answer application queries such as navigation.
4. `Agent` logic receives only `PerceptionFrame` plus delivered application packets.
5. `Engine` processes due packets to a barrier before decision for the tick.
6. `Commit` is the only layer that mutates `World`.
7. `sim-trace-core` records domain-agnostic packet flow.

## TODO

- [x] Create a standalone Rust crate.
- [x] Model `World`, `Person`, `Place`, and typed ids.
- [x] Add app-style query/response packets with `created_at` and `deliver_at`.
- [x] Add a navigation app that returns delayed route advice.
- [x] Add a person decision loop that cannot read global `World` directly.
- [x] Add tests for packet timing and deterministic commit.
- [x] Split trace data model into a domain-agnostic crate.
- [x] Move visualization into a separate trace viewer.
- [ ] Add hard causal messages for traffic reservation.
- [ ] Split soft application packets from hard simulation messages.
- [ ] Add spatial perception instead of the current tiny local placeholder.
- [x] Add a Bevy-facing snapshot builder.

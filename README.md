# citybuilder-rust

Native Rust simulation workspace for the city-builder.

This project was split from the browser TypeScript prototype in `../citybuilder`. The JS project remains a reference implementation for migration; new native work belongs here.

## Crates

- `city-sim-core`: minimal native simulation core spike.
- `bevy-city-viewer`: Bevy 2D viewer/app fed by `RenderSnapshot`.
- `packet`: packet/message runtime primitives.
- `sim-trace-core`: domain-agnostic trace data model.
- `native-city-viewer`: winit + softbuffer learning viewer.
- `time`: tick/time primitives.

## Commands

```sh
cargo test
cargo run -p city-sim-core --example trace
cargo run -p bevy-city-viewer
cargo run -p native-city-viewer

cargo install cargo-watch
cargo watch -x "run -p bevy-city-viewer"

```

## Docs

- `wiki/index.md`
- `wiki/hot.md`
- `wiki/current/native-simulation-engine-terms.md`

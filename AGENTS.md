# AGENTS.md

Rust-native city builder simulation workspace.

## What This Project Is

This project is the future native simulation core for the city-builder. It was split out from the browser TypeScript prototype at `../citybuilder`.

The TypeScript project remains a reference implementation for migration. Do not add new Rust work there.

## Start Here

For non-trivial work, read in this order:

1. `wiki/index.md`
2. `wiki/hot.md`
3. The relevant `wiki/current/*` source document.
4. The relevant `wiki/decisions/*` decision record.
5. The relevant `wiki/drafts/*` draft, only when current docs do not answer the question.
6. The relevant crate README or source module.

`wiki/current/` is the source-of-truth documentation space for this Rust project. `wiki/hot.md` is only the current working context; it must not override `wiki/current/`. Prefer small experiments with tests over broad rewrites.

## Layout

```text
bevy-city-viewer/       # Bevy 2D viewer/app consuming RenderSnapshot
city-sim-core/          # native simulation core spike
native-city-viewer/     # winit + softbuffer learning viewer
packet/                 # packet/message runtime primitives
sim-trace-core/         # domain-agnostic trace model
sim-trace-visualizer/   # browser trace visualizer
time/                   # tick/time primitives
wiki/                   # source docs, drafts, decisions, hot notes
```

## Commands

```sh
cargo test
cargo run -p bevy-city-viewer
cargo run -p native-city-viewer
cargo run -p city-sim-core --example trace
```

## Native Rules

- Keep interaction packet/message based. Actor and system communication should be observable through trace.
- `World` owns persistent source-of-truth state.
- `PacketRuntime` owns processing state such as queues and inboxes.
- Actor/application logic must not scan the whole `World` directly.
- Handlers do not mutate physical `Body` state directly.
- World mutation goes through action/request validation and then command/system execution.
- Trace is observational only and must not affect simulation results.
- Prefer deterministic tick/barrier tests before adding behavior.
- Do not add excessive defensive code; encode real invariants clearly and keep checks proportional to the risk.

## Relationship To The JS Project

`../citybuilder` is the current browser game prototype and migration reference.

Use it to understand domain behavior, but do not couple this workspace to its source tree. If a native decision changes a domain concept, update this project's `wiki/current/` first.

## Reference Sources

- `../citybuilder` is the browser TypeScript prototype and migration reference.
- `../citybound` is the original Citybound Rust codebase reference.
- `../kay` is the Kay actor-system source reference used by Citybound.

Use these repositories to understand prior domain and runtime ideas, but do not add new Rust work there or couple this workspace to their source trees.

## Response Style

- Answer in Korean.
- Keep prose concise and direct.
- Code, identifiers, file paths, commands, and commit messages stay in English.

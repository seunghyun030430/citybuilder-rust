# sim-trace-core

City-agnostic packet trace library.

This crate knows nothing about cities, people, navigation, delivery, or any
simulation domain. It only models packet flow:

- nodes
- phases
- packet events
- queue snapshots
- packet objects waiting inside queues

Simulation crates adapt their own domain events into these generic trace
objects. Visualizers consume the emitted JSON without depending on the
simulation crate.

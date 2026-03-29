**Simulation Core**
- [ ] Define core world state model (entities, components, resources, time, RNG state)
- [ ] Implement deterministic tick loop with fixed delta and seedable RNG
- [ ] Add event log stream with typed events and timestamps
- [ ] Implement physics basics (colliders, simple forces, constraints) behind feature flags
- [ ] Add replay system that can regenerate runs from seed + config + event log
- [ ] Provide serialization for world snapshots and event logs
- [ ] Add simulation unit tests for determinism and regression replay

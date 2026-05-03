# Simmer

Simmer is an early Bevy-based simulation and visualization project with explicit domains for AI, simulation, rendering, audio, export, scenarios, and UI.

## Intent

Build a simulation platform where world logic, presentation, export, and scenario tooling are split cleanly enough to evolve independently.

## Ambition

The architecture and roadmap docs suggest a broad product vision: a simulation sandbox that can render, export media, integrate audio, support AI agents, and grow into a polished experience over time.

## Current Status

The source tree already establishes domain modules and app startup, and the docs describe the target architecture. The implementation is still at an early foundation stage.

## Core Capabilities Or Focus Areas

- Bevy application bootstrap.
- Explicit domain separation across app/core/render/sim/ui/audio/export/scenario/ai.
- Architecture documentation that defines the intended module boundaries.
- Roadmap slices for simulation, rendering, export, tooling, audio, and AI.

## Project Layout

- `docs/`: project documentation, reference material, and roadmap notes.
- `src/`: Rust source for the main crate or application entrypoint.
- `Cargo.toml`: crate or workspace manifest and the first place to check for package structure.

## Setup And Requirements

- Rust toolchain.
- Platform support for Bevy/wgpu graphics.
- Scenario/content assets once the simulation surface matures.

## Build / Run / Test Commands

```bash
cargo build
cargo test
cargo run
```

## Notes, Limitations, Or Known Gaps

- This project is still foundation-first; many future-facing capabilities are documented before they are fully implemented.
- The domain split in `src/` is one of the most important current assets in the repo.

## Next Steps Or Roadmap Hints

- Turn the architecture doc into concrete plugin/module implementations one domain at a time.
- Keep cross-domain types in `core` so the app remains decomposable as features land.

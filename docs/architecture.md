**Architecture Overview**

This project is organized by domain to keep `main.rs` minimal and prevent cross-cutting logic from piling up in a single file.

**Layout**
- `src/main.rs` boots the app and wires modules together.
- `src/app/` owns app construction and environment setup.
- `src/core/` contains shared primitives (logging, IDs, time, events).
- `src/render/` owns rendering setup, camera, and visual pipelines.
- `src/sim/` owns simulation world state and systems.
- `src/ui/` owns HUD and presentation logic.
- `src/audio/` owns music/SFX scheduling.
- `src/export/` owns capture and encoding pipelines.
- `src/scenario/` owns TOML config and validation.
- `src/ai/` owns agent logic and competition frameworks.

**Rules**
- Keep `src/main.rs` minimal: only module declarations and app startup.
- New features live in their domain module, not in `main.rs`.
- Cross-domain shared types go in `src/core/`.
- Each domain module should expose a `Plugin` or `build_*` entrypoint.
- Avoid circular dependencies between domain modules.

---
applyTo: "crates/engine_core/**/*.rs"
---

# Engine Core Instructions

- Implement the **ECS** (Entity Component System), scheduler, plugin system, time handling, and assets API.
- Always document:
  - Why a system exists.
  - How it interacts with the world and scheduler.
- Provide examples of spawning and querying entities.
- Use unit tests for ECS operations:
  - Adding/removing components.
  - Running queries.
  - Running scheduled systems.
- Keep the API **simple but extensible**.

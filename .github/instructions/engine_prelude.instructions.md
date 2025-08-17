---
applyTo: "crates/engine_prelude/**/*.rs"
---

# Engine Prelude Instructions

- Only re-export common types from other crates.
- Document why each type is included (to reduce boilerplate for engine users).
- Keep this crate lightweight and avoid exposing unstable internals.

---
applyTo: "apps/editor/**/*.rs"
---

# Editor App Instructions

- Entry point for the full editor executable.
- Clearly explain initialization order:
  - Engine core setup.
  - Renderer setup.
  - Editor UI embedding.
- Document differences between:
  - Editor mode.
  - Runtime (play) mode.
- Ensure logging and error handling is clear (startup errors must be visible).

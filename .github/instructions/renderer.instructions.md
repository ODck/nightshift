---
applyTo: "crates/renderer/**/*.rs"
---

# Renderer Instructions

- Implement rendering using **WGPU** + **Winit**.
- Always document:
  - Why specific WGPU configurations are chosen (e.g., swapchain format).
  - How the render graph works and what passes exist.
- Use safe Rust wrappers around GPU resources.
- Favor **async resource loading** where possible.
- Include examples for:
  - Initializing a window with Winit.
  - Rendering a triangle with WGPU.

# Nightshift Game Engine

Nightshift is a modular, extensible game engine written in Rust (2025 edition, Rust 1.88.0). Its design philosophy emphasizes safety, flexibility, and ease of use for both game developers and tool creators.

## Project Goals

- **Modular Architecture:** Separate rendering, ECS (Entity Component System), editor, and prelude modules for clear responsibilities and easy extension.
- **Extensible ECS:** Minimal but flexible core ECS, allowing custom systems and components.
- **Safe GPU Abstractions:** Modern rendering pipeline built on `wgpu`, with safe wrappers around unsafe GPU code.
- **Editor-First:** The editor is the main interface for interacting with the engine, supporting rapid iteration and debugging.
- **Resource Management:** Efficient asset loading and lifetime management using Rust's ownership and concurrency features.

## Features

- **Entity Component System:** Fast, parallelizable ECS for game logic and simulation.
- **Rendering:** Vulkan-like pipeline via `wgpu`, supporting device/context loss handling.
- **Editor UI:** Built-in editor using `egui` for inspecting and modifying entities and components.
- **Resource Loader:** Lazy, thread-safe asset management using `Arc`.
- **Sandbox App:** Example game logic (triangle, spinning cube, moving camera) to teach engine usage.

## Getting Started

1. **Clone the repository:**
   ```sh
   git clone https://github.com/yourusername/nightshift.git
   ```
2. **Build the engine:**
   ```sh
   cargo build
   ```
3. **Run the sandbox app:**
   ```sh
   cargo run --package sandbox
   ```

## Documentation & Contribution

- All public APIs are documented with Rustdoc comments and inline explanations.
- See [`.github/code.instructions.md`](.github/code.instructions.md) for coding standards and best practices.
- Sandbox examples are in [`apps/sandbox`](apps/sandbox).
- Contributions are welcome! Please open issues or pull requests for bugs, features, or documentation improvements.

---

*Nightshift aims to be a safe, modern foundation for games and interactive tools in Rust. Explore, learn, and help us build the future of
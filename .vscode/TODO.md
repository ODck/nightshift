# 🦀 GameKit – Zero-to-Playable Checklist
> Tick each box in order. Do NOT skip levels.

## Level 0 – Repo Skeleton
- [x] `git init` + push empty repo to GitHub
- [x] Copy-paste the workspace `Cargo.toml` from the chat
- [x] `mkdir -p crates engine_prelude apps`
- [x] `cargo new --lib crates/engine_core`
- [x] `cargo new --lib crates/renderer`
- [x] `cargo new --lib crates/editor_ui`
- [x] `cargo new --lib crates/engine_prelude`
- [x] `cargo new --bin apps/sandbox`
- [x] `cargo new --bin apps/editor`
- [x] `cargo check --workspace` → must pass with 0 errors

## Level 1 – engine_core MVP
- [x] Add `bevy_ecs = "0.16"` to `engine_core/Cargo.toml`
- [x] Create `engine_core/src/lib.rs`:
  - re-export `bevy_ecs::prelude::*`
  - define `Transform` component (translation/rotation/scale)
- [x] `cargo test -p engine_core` → green
- [x] Add `Plugin` trait stub in `engine_core/src/plugin.rs`
- [x] Add `App` struct (thin wrapper around `World + Schedule`)
- [x] `cargo doc --open -p engine_core` → eyeball the docs

## Level 2 – renderer MVP
- [x] Add `wgpu = "0.25"` + `winit = "0.30"` to `scene_renderer/Cargo.toml`
- [x] Create `scene_renderer/src/lib.rs`:
  - `pub struct Renderer { device, queue, surface }`
  - `Renderer::new(window: &winit::window::Window) -> Result<Self, SurfaceError>`
- [x] `cargo check -p scene_renderer` → no winit type errors
- [x] Create `scene_renderer/examples/triangle.rs` (copy from wgpu hello-triangle)
- [x] `cargo run --example triangle` → colored triangle appears

## Level 3 – editor_ui shell
- [ ] Add `egui = "0.28"` + `egui-wgpu` + `egui-winit` to `editor_ui/Cargo.toml`
- [ ] Create `editor_ui/src/lib.rs`:
  - `pub fn run() { ... }` that opens a winit window
  - draws empty egui CentralPanel with “Hello Editor” label
- [ ] `cargo run -p editor` → window with egui shows

## Level 4 – engine_prelude convenience
- [ ] `engine_prelude/src/lib.rs`:
  - `pub use engine_core::*;`
  - `pub use renderer::*;`
- [ ] `apps/sandbox/src/main.rs`:
  - `use engine_prelude::*;`
  - create empty `App` and call `app.run()` (infinite loop for now)
- [ ] `cargo run -p sandbox` → compiles & loops cleanly

## Level 5 – first ECS system
- [ ] In `engine_core/src/systems.rs`:
  - add `fn spin_cube_system(mut q: Query<&mut Transform>) { ... }`
- [ ] Wire system into `App::default().add_systems(Update, spin_cube_system)`
- [ ] `cargo run -p sandbox` → console prints every frame (prove system runs)

## Level 6 – renderer integration
- [ ] `editor_ui` calls `renderer::Renderer::new()` at startup
- [ ] Pass `&mut renderer` to egui’s `Context::run(...)`
- [ ] Inside egui frame, add `ui.label("FPS");`
- [ ] `cargo run -p editor` → window shows both egui + wgpu clear color

## Level 7 – asset stub
- [ ] `engine_core/src/asset.rs`:
  - `struct Assets<T> { ... }` backed by `HashMap<Handle<T>, T>`
  - derive `serde` for `Handle<T>` so we can (de)serialize later
- [ ] `cargo test -p engine_core asset` → unit test passes

## Level 8 – hot-reload design (prep)
- [ ] Add `notify-debouncer-full = "0.3"` to `engine_core`
- [ ] Create `engine_core/src/hot_reload.rs` (empty module)
- [ ] Add `cargo feature = "hot-reload"` toggle in `engine_core/Cargo.toml`

## Level 9 – editor ↔ sandbox link
- [ ] `apps/editor/src/main.rs`:
  - load `apps/sandbox` as dynamic lib (`libloading`)
  - call exported `make_plugin()` symbol
- [ ] `apps/sandbox/src/lib.rs`:
  - `#[no_mangle] pub extern "C" fn make_plugin() -> Box<dyn Plugin>`
- [ ] `cargo build -p sandbox --release` produces `.so/.dll`
- [ ] `cargo run -p editor` → editor loads sandbox plugin successfully

## Level 10 – polish & safety
- [ ] Add `#![deny(clippy::all)]` to every crate
- [ ] `cargo clippy --workspace --fix --allow-dirty`
- [ ] `cargo fmt --all`
- [ ] Add MIT/Apache-2.0 license headers
- [ ] `git tag v0.1.0-alpha`

---
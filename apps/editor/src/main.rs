//! Nightshift Editor Application
//!
//! Entry point for the full editor executable.
//!
//! # Initialization Order
//! 1. Engine core setup (scene graph, ECS, assets).
//! 2. Renderer setup (WGPU, pipelines, surface).
//! 3. Editor UI embedding (egui panels, viewport).
//!
//! # Modes
//! - **Editor mode:** GUI panels, scene editing, inspector, asset browser.
//! - **Runtime (play) mode:** Runs the game loop, disables editing, uses runtime camera.
//!
//! # Error Handling
//! All startup errors are logged to stderr and shown in the editor window if possible.

use editor_ui::EditorApp;
use winit::{
    event_loop::{ControlFlow, EventLoop},
};


fn main() {
    unsafe { std::env::set_var("RUST_LOG", "debug") };
    env_logger::init();

    let event_loop = EventLoop::new().unwrap();
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = EditorApp::default();
    if let Err(e) = event_loop.run_app(&mut app) {
        eprintln!("Event loop error: {e}");
    }
}
//! Nightshift Editor UI
//!
//! This crate provides the complete editor interface for Nightshift engine,
//! including panels, widgets, and editor state management with command queue
//! support for safe UI-to-engine communication.
//!
//! # How UI widgets connect to engine state
//! The editor UI uses a command queue pattern to safely interact with the engine:
//!
//! 1. **UI Phase**: Widgets enqueue commands during immediate mode rendering
//! 2. **Execute Phase**: Commands are applied to engine core after UI completion
//! 3. **Update Phase**: Results update editor state for next frame display
//!
//! # Example: Complete editor integration
//! ```
//! use editor_ui::{EditorState, GuiRenderer};
//! use editor_ui::editor_commands::EditorCommand;
//! use engine_core::app::Core;
//!
//! let mut editor_state = EditorState::new();
//! let mut engine_core = Core::new();
//! let mut gui_renderer = GuiRenderer::new(&device, surface_format, &window);
//!
//! // UI rendering phase
//! gui_renderer.begin_frame(&window);
//! gui_renderer.draw_panels(&mut engine_core, &mut editor_state);
//! gui_renderer.end_frame(&device, &queue, &mut encoder, &view, &window);
//!
//! // Command execution phase
//! let created_entities = editor_state.execute_commands(&mut engine_core);
//! ```

pub mod editor_state;
pub mod editor_commands;
pub mod gui;
pub mod panels;

// Re-export main types for convenience
pub use editor_state::EditorState;
pub use editor_commands::{CommandQueue, EditorCommand, CommandResult};
pub use gui::{GuiRenderer, EditorPanel};
pub use panels::{SceneHierarchyPanel, InspectorPanel, AssetBrowserPanel, GameViewportPanel, DebugVisibilityPanel};


// Re-export the main EditorApp for binary usage
//#[cfg(feature = "app")]
pub mod editor_app;
//#[cfg(feature = "app")]
pub use editor_app::EditorApp;
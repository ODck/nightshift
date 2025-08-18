//! Editor panel implementations for Nightshift editor UI.
//!
//! This module contains all built-in editor panels that demonstrate
//! how UI widgets connect to engine state through the command queue system.
//!
//! # How UI widgets connect to engine state
//! Each panel demonstrates different patterns for engine integration:
//! - **Scene Hierarchy**: Entity management through ECS World queries and commands
//! - **Inspector**: Component editing with direct engine state access
//! - **Asset Browser**: Asset loading and registry management
//! - **Game Viewport**: Simulation controls and camera manipulation
//!
//! # Plugin extensibility
//! These panels serve as templates for custom editor extensions:
//! - Implement `EditorPanel` trait for new functionality
//! - Follow the established patterns for engine state access
//! - Use the command queue for deferred engine modifications
//! - Register panels with `GuiRenderer::add_panel()`

pub mod scene_hierarchy;
pub mod inspector;
pub mod asset_browser;
pub mod game_viewport;
pub mod debug_visibility;

// Re-export panel types for convenience
pub use scene_hierarchy::SceneHierarchyPanel;
pub use inspector::InspectorPanel;
pub use asset_browser::AssetBrowserPanel;
pub use game_viewport::GameViewportPanel;
pub use debug_visibility::DebugVisibilityPanel;
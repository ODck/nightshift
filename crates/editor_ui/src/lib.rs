//! Nightshift Editor UI
//!
//! This crate provides the complete editor interface for Nightshift engine,
//! including panels, widgets, and editor state management.
//!
//! # How it connects to engine core
//! - Uses engine_core::app::Core for ECS World access
//! - Maintains separate EditorState for UI-specific concerns
//! - Provides extensible panel system for editor functionality

pub mod editor_state;
pub mod gui;

// Re-export main types for convenience
pub use editor_state::EditorState;
pub use gui::{GuiRenderer, EditorPanel, SceneHierarchyPanel, AssetBrowserPanel};

// Re-export the main EditorApp for binary usage
//#[cfg(feature = "app")]
pub mod editor_app;
//#[cfg(feature = "app")]
pub use editor_app::EditorApp;
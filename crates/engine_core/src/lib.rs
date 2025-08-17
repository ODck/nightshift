//! Nightshift Engine Core Modules
//!
//! # Modules
//! - [`components`] - Entity Component System core types and logic.
//! - [`scene`] - Scene graph, hierarchy, and spatial organization.
//! - [`assets`] - Asset management and loading.
//! - [`physics`] - Physics simulation and collision detection.
//! - [`input`] - Input handling (keyboard, mouse, gamepad).
//! - [`time`] - Time management (delta time, timers, frame pacing).
//!
//! # Example
//! ```
//! use engine_core::components::*;
//! use engine_core::scene::*;
//! use engine_core::assets::*;
//! use engine_core::physics::*;
//! use engine_core::input::*;
//! use engine_core::time::*;
//! ```
pub use bevy_ecs::prelude::*;

pub mod components;
pub mod plugin;
pub mod app;
pub mod time;
pub mod input;

pub use components::transform::Transform;
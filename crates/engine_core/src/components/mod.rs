//! ECS components for Nightshift engine.
//!
//! # Why this module exists
//! Provides essential components for entity behavior in the ECS system,
//! following data-oriented design principles without UI dependencies.
//!
//! # How it interacts with the world and scheduler
//! - Components store pure data without behavior or UI logic
//! - Systems query components to implement game logic
//! - Components are serializable for save/load functionality
//! - Scheduler manages system execution over component data

pub mod transform;
pub mod name;
pub mod metadata;
pub mod core_bundle;

// Re-export core components
pub use transform::Transform;
pub use name::Name;
pub use metadata::ComponentMetadata;
pub use core_bundle::CoreBundle;

//! Nightshift Scene Renderer Library
//!
//! This module provides the core rendering infrastructure for the Nightshift engine.
//! 
//! # Modules
//! - [`pipelines`] - Graphics pipeline management and abstraction.
//! - [`resources`] - GPU resource management (buffers, textures, etc.).
//! - [`frame_graph`] - Frame graph for efficient render pass scheduling.
//! - [`renderer`] - Main renderer entry point and orchestration.
//!
//! # Example
//! ```
//! use scene_renderer::renderer::Renderer;
//! use scene_renderer::pipelines::*;
//! use scene_renderer::resources::*;
//! use scene_renderer::frame_graph::*;
//! ```


pub mod renderer;
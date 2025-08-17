//! Time management for Nightshift.
//!
//! Provides delta time, frame count, and timing utilities for systems.
//!
//! # Why this system exists
//! Time is essential for frame-based simulation, animation, and physics.
//!
//! # How it interacts
//! The `Time` resource is inserted into the World and accessed by systems.
//!
//! # Example
//! ```
//! use engine_core::time::Time;
//! let mut time = Time::default();
//! time.advance(0.016);
//! assert_eq!(time.delta_seconds(), 0.016);
//! ```

/// Time resource for simulation and animation.
#[derive(Debug, Clone, PartialEq)]
pub struct Time {
    delta_seconds: f32,
    frame: u64,
}

impl Default for Time {
    fn default() -> Self {
        Self {
            delta_seconds: 0.0,
            frame: 0,
        }
    }
}

impl Time {
    /// Advance time by delta seconds.
    pub fn advance(&mut self, delta: f32) {
        self.delta_seconds = delta;
        self.frame += 1;
    }

    /// Returns the time elapsed since last frame.
    pub fn delta_seconds(&self) -> f32 {
        self.delta_seconds
    }

    /// Returns the current frame count.
    pub fn frame(&self) -> u64 {
        self.frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_advance_and_query() {
        let mut time = Time::default();
        assert_eq!(time.delta_seconds(), 0.0);
        assert_eq!(time.frame(), 0);
        time.advance(0.016);
        assert_eq!(time.delta_seconds(), 0.016);
        assert_eq!(time.frame(), 1);
    }
}
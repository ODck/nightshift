//! Input handling for Nightshift.
//!
//! Provides keyboard and mouse state tracking for systems.
//!
//! # Why this system exists
//! Input is required for interactive gameplay and editor features.
//!
//! # How it interacts
//! The `InputState` resource is inserted into the World and updated by systems.
//!
//! # Example
//! ```
//! use engine_core::input::InputState;
//! let mut input = InputState::default();
//! input.set_key_pressed("Space", true);
//! assert!(input.is_key_pressed("Space"));
//! ```

use std::collections::HashMap;

/// Stores the state of keys and mouse buttons.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct InputState {
    keys: HashMap<&'static str, bool>,
    mouse_buttons: HashMap<&'static str, bool>,
}

impl InputState {
    /// Set the pressed state of a key.
    pub fn set_key_pressed(&mut self, key: &'static str, pressed: bool) {
        self.keys.insert(key, pressed);
    }

    /// Check if a key is pressed.
    pub fn is_key_pressed(&self, key: &'static str) -> bool {
        *self.keys.get(key).unwrap_or(&false)
    }

    /// Set the pressed state of a mouse button.
    pub fn set_mouse_pressed(&mut self, button: &'static str, pressed: bool) {
        self.mouse_buttons.insert(button, pressed);
    }

    /// Check if a mouse button is pressed.
    pub fn is_mouse_pressed(&self, button: &'static str) -> bool {
        *self.mouse_buttons.get(button).unwrap_or(&false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_and_mouse_input() {
        let mut input = InputState::default();
        input.set_key_pressed("Space", true);
        assert!(input.is_key_pressed("Space"));
        input.set_key_pressed("Space", false);
        assert!(!input.is_key_pressed("Space"));

        input.set_mouse_pressed("Left", true);
        assert!(input.is_mouse_pressed("Left"));
        input.set_mouse_pressed("Left", false);
        assert!(!input.is_mouse_pressed("Left"));
    }
}
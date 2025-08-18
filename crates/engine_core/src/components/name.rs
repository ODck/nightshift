//! Name component for entity identification and editor display.
//!
//! # Why this component exists
//! Name components provide human-readable identification for entities,
//! improving editor usability and debugging capabilities in the ECS.
//!
//! # How it interacts with the world and scheduler
//! - Editor systems use names for display in scene hierarchy
//! - Debug systems include names in log messages for clarity
//! - Search systems enable finding entities by name
//! - Serialization systems use names for entity references

use bevy_ecs::component::Component;
use std::any::Any;

/// Name component for entity identification and editor display.
///
/// # How it interacts with the world
/// Essential component for editor usability and debugging:
/// - Scene hierarchy displays as entity labels instead of raw IDs
/// - Inspector panel provides editable name field for renaming
/// - Debug systems include names in log messages for clarity
/// - Search and filter systems enable finding entities by name
///
/// # Example: Spawning named entities
/// ```rust
/// use engine_core::components::Name;
/// use bevy_ecs::world::World;
///
/// let mut world = World::new();
/// let player = world.spawn(Name::new("Player Character")).id();
/// let enemy = world.spawn(Name::new("Goblin Warrior")).id();
///     
/// // Query entities by name for debugging
/// let mut query = world.query::<&Name>();
/// for name in query.iter(&world) {
///     println!("Entity: {}", name.as_str());
/// }
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash, Component)]
pub struct Name {
    /// The display name of the entity
    name: String,
}

impl Name {
    /// Creates a new name component.
    ///
    /// # Arguments
    /// * `name` - The display name for the entity
    ///
    /// # How it interacts with the world
    /// Name creation for entities that need editor identification,
    /// typically used during entity spawning in creation systems.
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }

    /// Gets the name as a string slice.
    ///
    /// # Returns
    /// String slice reference to the entity name
    ///
    /// # How it interacts with the world
    /// Read access for editor UI display and debug logging,
    /// without transferring ownership of the name string.
    pub fn as_str(&self) -> &str {
        &self.name
    }

    /// Sets a new name for the entity.
    ///
    /// # Arguments
    /// * `name` - New display name
    ///
    /// # How it interacts with the world
    /// Name updates through inspector panel editing,
    /// triggering UI refresh in scene hierarchy display.
    pub fn set(&mut self, name: impl Into<String>) {
        self.name = name.into();
    }

    /// Checks if the name is empty.
    ///
    /// # Returns
    /// True if the name string is empty
    pub fn is_empty(&self) -> bool {
        self.name.is_empty()
    }

    /// Gets the length of the name string.
    ///
    /// # Returns
    /// Number of characters in the name
    pub fn len(&self) -> usize {
        self.name.len()
    }
}

impl Default for Name {
    /// Creates a default name component with "Entity" as the name.
    ///
    /// # How it interacts with the world
    /// Default naming for entities created without explicit names,
    /// providing consistent fallback identification in editor systems.
    fn default() -> Self {
        Self::new("Entity")
    }
}

impl std::fmt::Display for Name {
    /// Formats the name for display purposes.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.name)
    }
}

impl From<String> for Name {
    /// Creates a name component from a String.
    fn from(name: String) -> Self {
        Self::new(name)
    }
}

impl From<&str> for Name {
    /// Creates a name component from a string slice.
    fn from(name: &str) -> Self {
        Self::new(name)
    }
}

impl AsRef<str> for Name {
    /// Gets a string slice reference to the name.
    fn as_ref(&self) -> &str {
        &self.name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn name_creation() {
        let name = Name::new("Test Entity");
        assert_eq!(name.as_str(), "Test Entity");
        assert!(!name.is_empty());
        assert_eq!(name.len(), 11);
    }

    #[test]
    fn name_default() {
        let name = Name::default();
        assert_eq!(name.as_str(), "Entity");
        assert!(!name.is_empty());
    }

    #[test]
    fn name_setting() {
        let mut name = Name::new("Initial");
        assert_eq!(name.as_str(), "Initial");
        
        name.set("Updated");
        assert_eq!(name.as_str(), "Updated");
    }

    #[test]
    fn name_empty_check() {
        let empty_name = Name::new("");
        assert!(empty_name.is_empty());
        assert_eq!(empty_name.len(), 0);
        
        let non_empty = Name::new("Test");
        assert!(!non_empty.is_empty());
        assert_eq!(non_empty.len(), 4);
    }

    #[test]
    fn name_display() {
        let name = Name::new("Display Test");
        let formatted = format!("{}", name);
        assert_eq!(formatted, "Display Test");
    }

    #[test]
    fn name_conversions() {
        // From String
        let name_from_string = Name::from("String Name".to_string());
        assert_eq!(name_from_string.as_str(), "String Name");
        
        // From &str
        let name_from_str = Name::from("Str Name");
        assert_eq!(name_from_str.as_str(), "Str Name");
        
        // AsRef<str>
        let name = Name::new("Reference Test");
        let str_ref: &str = name.as_ref();
        assert_eq!(str_ref, "Reference Test");
    }

    #[test]
    fn name_equality() {
        let name1 = Name::new("Same Name");
        let name2 = Name::new("Same Name");
        let name3 = Name::new("Different Name");
        
        assert_eq!(name1, name2);
        assert_ne!(name1, name3);
    }

    #[test]
    fn name_clone() {
        let original = Name::new("Original");
        let cloned = original.clone();
        
        assert_eq!(original, cloned);
        assert_eq!(original.as_str(), cloned.as_str());
    }

    #[test]
    fn name_hash() {
        use std::collections::HashSet;
        
        let mut names = HashSet::new();
        names.insert(Name::new("Unique"));
        names.insert(Name::new("Unique")); // Duplicate
        names.insert(Name::new("Different"));
        
        assert_eq!(names.len(), 2); // Only unique names
    }
}
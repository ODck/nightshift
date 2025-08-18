//! Component metadata system for editor integration.
//!
//! # Why this module exists
//! Provides a bridge between pure ECS components and editor functionality
//! without coupling engine core to UI concerns. Components can optionally
//! provide metadata for enhanced editor experience.
//!
//! # How it interacts with the world and scheduler
//! - Metadata is purely descriptive and doesn't affect ECS operations
//! - Editor systems can query metadata to enhance user experience
//! - Serialization systems can use metadata for save/load functionality

use std::any::TypeId;
use std::collections::HashMap;

/// Metadata describing a component type for editor integration.
///
/// # Why this exists
/// Enables rich editor experience without coupling components to UI code.
/// Components can optionally provide display information and validation rules.
///
/// # Example: Registering component metadata
/// ```rust
/// use engine_core::components::ComponentMetadata;
/// use std::any::TypeId;
///
/// let metadata = ComponentMetadata::new("Transform")
///     .with_description("Position, rotation, and scale in 3D space")
///     .with_icon("🔧")
///     .removable(false);
/// 
/// let mut registry = ComponentMetadataRegistry::new();
/// registry.register::<MyComponent>(metadata);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct ComponentMetadata {
    /// Human-readable component name
    pub name: &'static str,
    /// Optional component description
    pub description: Option<&'static str>,
    /// Optional icon for UI display
    pub icon: Option<&'static str>,
    /// Whether the component can be safely removed
    pub removable: bool,
    /// Optional category for grouping in editor
    pub category: Option<&'static str>,
}

impl ComponentMetadata {
    /// Creates new component metadata with the given name.
    ///
    /// # Arguments
    /// * `name` - Human-readable component name
    pub fn new(name: &'static str) -> Self {
        Self {
            name,
            description: None,
            icon: None,
            removable: true,
            category: None,
        }
    }

    /// Sets the component description.
    ///
    /// # Arguments
    /// * `description` - Brief description of the component's purpose
    pub fn with_description(mut self, description: &'static str) -> Self {
        self.description = Some(description);
        self
    }

    /// Sets the component icon.
    ///
    /// # Arguments
    /// * `icon` - Unicode emoji or symbol for UI display
    pub fn with_icon(mut self, icon: &'static str) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Sets whether the component can be removed.
    ///
    /// # Arguments
    /// * `removable` - Whether the component can be safely removed
    pub fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    /// Sets the component category.
    ///
    /// # Arguments
    /// * `category` - Category name for grouping related components
    pub fn with_category(mut self, category: &'static str) -> Self {
        self.category = Some(category);
        self
    }
}

/// Registry for component metadata.
///
/// # Why this exists
/// Provides a centralized location for component display information
/// that can be queried by editor systems without coupling to specific components.
///
/// # How it interacts with the world and scheduler
/// - Populated during engine initialization or plugin loading
/// - Queried by editor systems for component display and management
/// - Does not affect ECS operations or performance
#[derive(Debug, Default)]
pub struct ComponentMetadataRegistry {
    /// Map from component TypeId to metadata
    metadata: HashMap<TypeId, ComponentMetadata>,
}

impl ComponentMetadataRegistry {
    /// Creates a new empty metadata registry.
    pub fn new() -> Self {
        Self {
            metadata: HashMap::new(),
        }
    }

    /// Registers metadata for a component type.
    ///
    /// # Type Parameters
    /// * `T` - Component type to register metadata for
    ///
    /// # Arguments
    /// * `metadata` - Component metadata information
    ///
    /// # Example: Registering core component metadata
    /// ```rust
    /// use engine_core::components::{ComponentMetadata, ComponentMetadataRegistry, Transform};
    ///
    /// let mut registry = ComponentMetadataRegistry::new();
    /// 
    /// registry.register::<Transform>(
    ///     ComponentMetadata::new("Transform")
    ///         .with_description("Position, rotation, and scale in 3D space")
    ///         .with_icon("🔧")
    ///         .removable(false)
    ///         .with_category("Spatial")
    /// );
    /// ```
    pub fn register<T: 'static>(&mut self, metadata: ComponentMetadata) {
        self.metadata.insert(TypeId::of::<T>(), metadata);
    }

    /// Gets metadata for a component type.
    ///
    /// # Type Parameters
    /// * `T` - Component type to get metadata for
    ///
    /// # Returns
    /// Optional reference to component metadata
    pub fn get<T: 'static>(&self) -> Option<&ComponentMetadata> {
        self.metadata.get(&TypeId::of::<T>())
    }

    /// Gets metadata by TypeId.
    ///
    /// # Arguments
    /// * `type_id` - TypeId of the component
    ///
    /// # Returns
    /// Optional reference to component metadata
    pub fn get_by_id(&self, type_id: TypeId) -> Option<&ComponentMetadata> {
        self.metadata.get(&type_id)
    }

    /// Returns all registered component metadata.
    ///
    /// # Returns
    /// Iterator over (TypeId, ComponentMetadata) pairs
    pub fn all_metadata(&self) -> impl Iterator<Item = (TypeId, &ComponentMetadata)> {
        self.metadata.iter().map(|(id, meta)| (*id, meta))
    }

    /// Returns component metadata grouped by category.
    ///
    /// # Returns
    /// HashMap mapping category names to component metadata
    pub fn by_category(&self) -> HashMap<&str, Vec<(TypeId, &ComponentMetadata)>> {
        let mut categories: HashMap<&str, Vec<(TypeId, &ComponentMetadata)>> = HashMap::new();
        
        for (type_id, metadata) in self.metadata.iter() {
            let category = metadata.category.unwrap_or("Uncategorized");
            categories.entry(category).or_default().push((*type_id, metadata));
        }
        
        categories
    }
}

/// Creates a registry with metadata for core components.
///
/// # Why this function exists
/// Provides default metadata for engine core components,
/// reducing boilerplate in typical engine initialization.
///
/// # Returns
/// ComponentMetadataRegistry with core components registered
///
/// # Example: Using default metadata registry
/// ```rust
/// use engine_core::components::create_core_metadata_registry;
///
/// let registry = create_core_metadata_registry();
/// 
/// // Registry now contains metadata for Transform, Name, etc.
/// let transform_meta = registry.get::<Transform>();
/// assert!(transform_meta.is_some());
/// ```
pub fn create_core_metadata_registry() -> ComponentMetadataRegistry {
    let mut registry = ComponentMetadataRegistry::new();
    
    // Register Transform metadata
    registry.register::<crate::components::Transform>(
        ComponentMetadata::new("Transform")
            .with_description("Position, rotation, and scale in 3D space")
            .with_icon("🔧")
            .removable(false)
            .with_category("Spatial")
    );
    
    // Register Name metadata
    registry.register::<crate::components::Name>(
        ComponentMetadata::new("Name")
            .with_description("Human-readable entity identifier")
            .with_icon("📝")
            .removable(true)
            .with_category("Identity")
    );
        
    registry
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::{Transform, Name};

    #[test]
    fn component_metadata_creation() {
        let metadata = ComponentMetadata::new("Test Component")
            .with_description("A test component")
            .with_icon("🔧")
            .removable(false)
            .with_category("Testing");
            
        assert_eq!(metadata.name, "Test Component");
        assert_eq!(metadata.description, Some("A test component"));
        assert_eq!(metadata.icon, Some("🔧"));
        assert!(!metadata.removable);
        assert_eq!(metadata.category, Some("Testing"));
    }

    #[test]
    fn registry_registration_and_retrieval() {
        let mut registry = ComponentMetadataRegistry::new();
        
        let metadata = ComponentMetadata::new("Transform")
            .with_description("Position and rotation")
            .with_icon("🔧");
            
        registry.register::<Transform>(metadata.clone());
        
        let retrieved = registry.get::<Transform>();
        assert!(retrieved.is_some());
        assert_eq!(retrieved.unwrap().name, "Transform");
    }

    #[test]
    fn registry_by_type_id() {
        let mut registry = ComponentMetadataRegistry::new();
        
        registry.register::<Transform>(
            ComponentMetadata::new("Transform").with_category("Spatial")
        );
        
        let type_id = TypeId::of::<Transform>();
        let metadata = registry.get_by_id(type_id);
        assert!(metadata.is_some());
        assert_eq!(metadata.unwrap().name, "Transform");
    }

    #[test]
    fn registry_by_category() {
        let mut registry = ComponentMetadataRegistry::new();
        
        registry.register::<Transform>(
            ComponentMetadata::new("Transform").with_category("Spatial")
        );
        registry.register::<Name>(
            ComponentMetadata::new("Name").with_category("Identity")
        );
        
        let categories = registry.by_category();
        assert!(categories.contains_key("Spatial"));
        assert!(categories.contains_key("Identity"));
        assert_eq!(categories["Spatial"].len(), 1);
        assert_eq!(categories["Identity"].len(), 1);
    }

    #[test]
    fn core_metadata_registry() {
        let registry = create_core_metadata_registry();
        
        // Verify core components are registered
        assert!(registry.get::<Transform>().is_some());
        assert!(registry.get::<Name>().is_some());
        
        let transform_meta = registry.get::<Transform>().unwrap();
        assert_eq!(transform_meta.name, "Transform");
        assert_eq!(transform_meta.icon, Some("🔧"));
        assert!(!transform_meta.removable);
    }

    #[test]
    fn metadata_all_and_categories() {
        let registry = create_core_metadata_registry();
        
        let all_metadata: Vec<_> = registry.all_metadata().collect();
        assert!(all_metadata.len() >= 2); // At least Transform and Name
        
        let categories = registry.by_category();
        assert!(categories.contains_key("Spatial"));
        assert!(categories.contains_key("Identity"));
    }
}
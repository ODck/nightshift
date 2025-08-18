//! Core component bundle for essential entity functionality in Nightshift.
//!
//! # Why this module exists
//! CoreBundle provides a standardized set of components that every spatial entity
//! should have, ensuring consistent entity creation and immediate editor usability.
//! This follows ECS best practices by grouping related components into bundles.
//!
//! # How it interacts with the world and scheduler
//! - Spawning systems use CoreBundle for consistent entity initialization
//! - Spatial systems query Transform for position/rotation operations
//! - Editor systems query Name for display and identification
//! - Bundle pattern reduces boilerplate in entity creation systems
//!
//! # Example: Using CoreBundle for entity spawning
//! ```rust
//! use engine_core::components::CoreBundle;
//! use bevy_ecs::world::World;
//! use glam::Vec3;
//!
//! let mut world = World::new();
//! 
//! // Spawn with default transform
//! let player = world.spawn(CoreBundle::new("Player")).id();
//! 
//! // Spawn with custom position
//! let enemy = world.spawn(CoreBundle::with_position("Enemy", Vec3::new(10.0, 0.0, 5.0))).id();
//! 
//! // Spawn with full custom transform
//! let powerup = world.spawn(CoreBundle::with_transform(
//!     "Health Potion",
//!     Transform::new(Vec3::new(5.0, 1.0, 0.0), Quat::IDENTITY, Vec3::splat(0.5))
//! )).id();
//! 
//! // Query entities with core components
//! let mut query = world.query::<(&Transform, &Name)>();
//! for (transform, name) in query.iter(&world) {
//!     println!("Entity '{}' at {:?}", name.as_str(), transform.translation);
//! }
//! ```

use crate::components::{Transform, Name};
use bevy_ecs::bundle::Bundle;
use glam::{Vec3, Quat};

/// Bundle of essential components for spatial entities in Nightshift.
///
/// # Why this exists
/// CoreBundle ensures consistent entity creation with fundamental components
/// required for spatial representation and editor interaction. This pattern:
/// - Reduces boilerplate in entity spawning systems
/// - Guarantees entities have essential components for engine systems
/// - Provides convenient constructors for common initialization patterns
/// - Enables immediate editor functionality for newly created entities
///
/// # How it interacts with the world and scheduler
/// - **Spawning Systems**: Use CoreBundle for standardized entity creation
/// - **Spatial Systems**: Query Transform for position, rotation, scale operations
/// - **Editor Systems**: Query Name for entity identification and display
/// - **Rendering Systems**: Transform provides world matrix for shader uniforms
/// - **Physics Systems**: Transform defines collision shape placement in world
///
/// # Bundle Components
/// - [`Transform`]: Position, rotation, and scale in 3D space
/// - [`Name`]: Human-readable identifier for editor and debugging
///
/// # Example: Different entity creation patterns
/// ```rust
/// use engine_core::components::CoreBundle;
/// use bevy_ecs::world::World;
/// use glam::{Vec3, Quat};
///
/// let mut world = World::new();
/// 
/// // Basic entity with default transform
/// world.spawn(CoreBundle::new("Basic Entity"));
/// 
/// // Entity at specific position
/// world.spawn(CoreBundle::with_position("Positioned Entity", Vec3::new(1.0, 2.0, 3.0)));
/// 
/// // Entity with custom rotation
/// world.spawn(CoreBundle::with_rotation("Rotated Entity", Quat::from_rotation_y(45.0_f32.to_radians())));
/// 
/// // Entity with custom scale
/// world.spawn(CoreBundle::with_scale("Scaled Entity", Vec3::splat(2.0)));
/// 
/// // Entity with full custom transform
/// world.spawn(CoreBundle::with_transform(
///     "Custom Entity",
///     Transform::new(Vec3::new(1.0, 2.0, 3.0), Quat::IDENTITY, Vec3::ONE)
/// ));
/// ```
#[derive(Debug, Clone, PartialEq, Bundle)]
pub struct CoreBundle {
    /// Transform component for spatial properties
    pub transform: Transform,
    /// Name component for identification and editor display
    pub name: Name,
}

impl CoreBundle {
    /// Creates a core bundle with default transform and specified name.
    ///
    /// # Arguments
    /// * `name` - Display name for the entity
    ///
    /// # Returns
    /// CoreBundle with identity transform and specified name
    ///
    /// # How it interacts with the world
    /// Creates entities that immediately participate in spatial and editor systems
    /// with predictable default state (origin position, no rotation, unit scale).
    ///
    /// # Example: Basic entity creation
    /// ```rust
    /// use engine_core::components::CoreBundle;
    /// use bevy_ecs::world::World;
    ///
    /// let mut world = World::new();
    /// let entity = world.spawn(CoreBundle::new("Player Character")).id();
    /// 
    /// // Entity now has Transform (at origin) and Name components
    /// assert!(world.entity(entity).contains::<Transform>());
    /// assert!(world.entity(entity).contains::<Name>());
    /// ```
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            transform: Transform::default(),
            name: Name::new(name),
        }
    }

    /// Creates a core bundle with custom transform and specified name.
    ///
    /// # Arguments
    /// * `name` - Display name for the entity
    /// * `transform` - Initial spatial properties
    ///
    /// # Returns
    /// CoreBundle with specified transform and name
    ///
    /// # How it interacts with the world
    /// Enables precise entity placement for level design, procedural generation,
    /// and asset loading systems that need specific spatial initialization.
    pub fn with_transform(name: impl Into<String>, transform: Transform) -> Self {
        Self {
            transform,
            name: Name::new(name),
        }
    }

    /// Creates a core bundle with specified position and default rotation/scale.
    ///
    /// # Arguments
    /// * `name` - Display name for the entity
    /// * `position` - Initial world position
    ///
    /// # Returns
    /// CoreBundle with specified position, identity rotation, and unit scale
    ///
    /// # How it interacts with the world
    /// Common pattern for spawning entities at specific locations while
    /// maintaining default orientation and size (enemies, pickups, etc.).
    ///
    /// # Example: Positioned entity creation
    /// ```rust
    /// use engine_core::components::CoreBundle;
    /// use glam::Vec3;
    ///
    /// let bundle = CoreBundle::with_position("Enemy Spawn", Vec3::new(10.0, 0.0, 5.0));
    /// assert_eq!(bundle.transform.translation, Vec3::new(10.0, 0.0, 5.0));
    /// assert_eq!(bundle.name.as_str(), "Enemy Spawn");
    /// ```
    pub fn with_position(name: impl Into<String>, position: Vec3) -> Self {
        Self {
            transform: Transform::from_translation(position),
            name: Name::new(name),
        }
    }

    /// Creates a core bundle with specified rotation and default position/scale.
    ///
    /// # Arguments
    /// * `name` - Display name for the entity
    /// * `rotation` - Initial rotation quaternion
    ///
    /// # Returns
    /// CoreBundle with specified rotation, zero translation, and unit scale
    ///
    /// # How it interacts with the world
    /// Useful for spawning entities with specific orientations, such as
    /// directional lights, cameras, or oriented decorative objects.
    pub fn with_rotation(name: impl Into<String>, rotation: Quat) -> Self {
        Self {
            transform: Transform::from_rotation(rotation),
            name: Name::new(name),
        }
    }

    /// Creates a core bundle with specified scale and default position/rotation.
    ///
    /// # Arguments
    /// * `name` - Display name for the entity
    /// * `scale` - Initial scale vector
    ///
    /// # Returns
    /// CoreBundle with specified scale, zero translation, and identity rotation
    ///
    /// # How it interacts with the world
    /// Enables spawning entities with non-uniform scaling for size variations
    /// while maintaining standard position and orientation.
    pub fn with_scale(name: impl Into<String>, scale: Vec3) -> Self {
        Self {
            transform: Transform::from_scale(scale),
            name: Name::new(name),
        }
    }

    /// Creates a core bundle with specified position and rotation, unit scale.
    ///
    /// # Arguments
    /// * `name` - Display name for the entity
    /// * `position` - Initial world position
    /// * `rotation` - Initial rotation quaternion
    ///
    /// # Returns
    /// CoreBundle with specified position and rotation, unit scale
    ///
    /// # How it interacts with the world
    /// Common pattern for precisely positioned and oriented entities
    /// such as spawn points, waypoints, or placed objects.
    pub fn with_position_rotation(name: impl Into<String>, position: Vec3, rotation: Quat) -> Self {
        Self {
            transform: Transform::new(position, rotation, Vec3::ONE),
            name: Name::new(name),
        }
    }

    /// Creates a core bundle with uniform scale applied to all axes.
    ///
    /// # Arguments
    /// * `name` - Display name for the entity
    /// * `uniform_scale` - Scale factor applied to all axes
    ///
    /// # Returns
    /// CoreBundle with uniform scale, zero translation, and identity rotation
    ///
    /// # How it interacts with the world
    /// Convenient for creating size variants of entities while maintaining
    /// proportions (small/medium/large versions of objects).
    ///
    /// # Example: Uniform scaling
    /// ```rust
    /// use engine_core::components::CoreBundle;
    /// use glam::Vec3;
    ///
    /// let small_tree = CoreBundle::with_uniform_scale("Small Tree", 0.5);
    /// let large_tree = CoreBundle::with_uniform_scale("Large Tree", 2.0);
    /// 
    /// assert_eq!(small_tree.transform.scale, Vec3::splat(0.5));
    /// assert_eq!(large_tree.transform.scale, Vec3::splat(2.0));
    /// ```
    pub fn with_uniform_scale(name: impl Into<String>, uniform_scale: f32) -> Self {
        Self {
            transform: Transform::from_scale(Vec3::splat(uniform_scale)),
            name: Name::new(name),
        }
    }

    /// Gets the entity name as a string slice.
    ///
    /// # Returns
    /// String slice reference to the entity name
    ///
    /// # How it interacts with the world
    /// Provides read access to entity name for logging, debugging,
    /// and editor display without transferring ownership.
    pub fn name(&self) -> &str {
        self.name.as_str()
    }

    /// Gets a reference to the transform component.
    ///
    /// # Returns
    /// Reference to the transform component
    ///
    /// # How it interacts with the world
    /// Enables inspection of spatial properties before spawning
    /// for validation or modification in spawning systems.
    pub fn transform(&self) -> &Transform {
        &self.transform
    }

    /// Gets a mutable reference to the transform component.
    ///
    /// # Returns
    /// Mutable reference to the transform component
    ///
    /// # How it interacts with the world
    /// Allows modification of spatial properties in the bundle
    /// before entity spawning for dynamic initialization.
    pub fn transform_mut(&mut self) -> &mut Transform {
        &mut self.transform
    }
}

impl Default for CoreBundle {
    /// Creates a default core bundle with "Entity" name and identity transform.
    ///
    /// # How it interacts with the world
    /// Provides fallback entity creation for systems that need entities
    /// but don't have specific naming or spatial requirements.
    fn default() -> Self {
        Self::new("Entity")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_ecs::world::World;
    use glam::{Vec3, Quat};

    #[test]
    fn core_bundle_creation_patterns() {
        // Basic creation
        let basic = CoreBundle::new("Test Entity");
        assert_eq!(basic.name(), "Test Entity");
        assert_eq!(basic.transform, Transform::default());

        // With position
        let positioned = CoreBundle::with_position("Positioned", Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(positioned.transform.translation, Vec3::new(1.0, 2.0, 3.0));
        assert_eq!(positioned.transform.rotation, Quat::IDENTITY);
        assert_eq!(positioned.transform.scale, Vec3::ONE);

        // With rotation
        let rotation = Quat::from_rotation_y(90.0_f32.to_radians());
        let rotated = CoreBundle::with_rotation("Rotated", rotation);
        assert_eq!(rotated.transform.rotation, rotation);
        assert_eq!(rotated.transform.translation, Vec3::ZERO);

        // With scale
        let scaled = CoreBundle::with_scale("Scaled", Vec3::new(2.0, 1.0, 0.5));
        assert_eq!(scaled.transform.scale, Vec3::new(2.0, 1.0, 0.5));

        // With uniform scale
        let uniform = CoreBundle::with_uniform_scale("Uniform", 1.5);
        assert_eq!(uniform.transform.scale, Vec3::splat(1.5));

        // With position and rotation
        let pos_rot = CoreBundle::with_position_rotation("PosRot", Vec3::X, rotation);
        assert_eq!(pos_rot.transform.translation, Vec3::X);
        assert_eq!(pos_rot.transform.rotation, rotation);
        assert_eq!(pos_rot.transform.scale, Vec3::ONE);
    }

    #[test]
    fn core_bundle_with_custom_transform() {
        let custom_transform = Transform::new(
            Vec3::new(1.0, 2.0, 3.0),
            Quat::from_rotation_z(45.0_f32.to_radians()),
            Vec3::new(2.0, 1.0, 0.5),
        );
        
        let bundle = CoreBundle::with_transform("Custom Entity", custom_transform.clone());
        assert_eq!(bundle.name(), "Custom Entity");
        assert_eq!(bundle.transform, custom_transform);
    }

    #[test]
    fn core_bundle_default() {
        let bundle = CoreBundle::default();
        assert_eq!(bundle.name(), "Entity");
        assert_eq!(bundle.transform, Transform::default());
    }

    #[test]
    fn core_bundle_accessors() {
        let mut bundle = CoreBundle::new("Test");
        
        // Name access
        assert_eq!(bundle.name(), "Test");
        
        // Transform access
        let transform_ref = bundle.transform();
        assert_eq!(transform_ref.translation, Vec3::ZERO);
        
        // Mutable transform access
        let transform_mut = bundle.transform_mut();
        transform_mut.translation = Vec3::new(5.0, 0.0, 0.0);
        assert_eq!(bundle.transform.translation, Vec3::new(5.0, 0.0, 0.0));
    }

    #[test]
    fn spawn_entities_with_core_bundle() {
        let mut world = World::new();
        
        // Spawn multiple entities with different patterns
        let basic = world.spawn(CoreBundle::new("Basic")).id();
        let positioned = world.spawn(CoreBundle::with_position("Positioned", Vec3::X)).id();
        let scaled = world.spawn(CoreBundle::with_uniform_scale("Scaled", 2.0)).id();
        
        // Verify entities exist with correct components
        assert!(world.entity(basic).contains::<Transform>());
        assert!(world.entity(basic).contains::<Name>());
        assert!(world.entity(positioned).contains::<Transform>());
        assert!(world.entity(positioned).contains::<Name>());
        assert!(world.entity(scaled).contains::<Transform>());
        assert!(world.entity(scaled).contains::<Name>());
        
        // Verify component data
        let basic_name = world.entity(basic).get::<Name>().unwrap();
        assert_eq!(basic_name.as_str(), "Basic");
        
        let positioned_transform = world.entity(positioned).get::<Transform>().unwrap();
        assert_eq!(positioned_transform.translation, Vec3::X);
        
        let scaled_transform = world.entity(scaled).get::<Transform>().unwrap();
        assert_eq!(scaled_transform.scale, Vec3::splat(2.0));
    }

    #[test]
    fn query_core_bundle_components() {
        let mut world = World::new();
        
        // Spawn entities with core bundle
        world.spawn(CoreBundle::new("Entity 1"));
        world.spawn(CoreBundle::with_position("Entity 2", Vec3::new(5.0, 0.0, 0.0)));
        world.spawn(CoreBundle::with_uniform_scale("Entity 3", 0.5));
        
        // Query all entities with Transform and Name
        let mut query = world.query::<(&Transform, &Name)>();
        let entities: Vec<_> = query.iter(&world).collect();
        assert_eq!(entities.len(), 3);
        
        // Verify entity names
        let names: Vec<&str> = entities.iter().map(|(_, name)| name.as_str()).collect();
        assert!(names.contains(&"Entity 1"));
        assert!(names.contains(&"Entity 2"));
        assert!(names.contains(&"Entity 3"));
        
        // Query specific positioned entity
        let positioned_entities: Vec<_> = query
            .iter(&world)
            .filter(|(transform, _)| transform.translation.x > 0.0)
            .collect();
        assert_eq!(positioned_entities.len(), 1);
        assert_eq!(positioned_entities[0].1.as_str(), "Entity 2");
    }

    #[test]
    fn run_system_with_core_bundle_entities() {
        use bevy_ecs::system::{Query, IntoSystem, System};
        
        /// System that moves all entities with positive X position
        fn movement_system(mut query: Query<&mut Transform>) {
            for mut transform in query.iter_mut() {
                if transform.translation.x > 0.0 {
                    transform.translation.x += 1.0;
                }
            }
        }
        
        let mut world = World::new();
        
        // Spawn entities at different positions
        world.spawn(CoreBundle::with_position("Origin", Vec3::ZERO));
        world.spawn(CoreBundle::with_position("Positive", Vec3::new(5.0, 0.0, 0.0)));
        world.spawn(CoreBundle::with_position("Negative", Vec3::new(-5.0, 0.0, 0.0)));
        
        // Run movement system
        let mut system = IntoSystem::into_system(movement_system);
        system.initialize(&mut world);
        system.run((), &mut world);
        
        // Verify only positive X entities moved
        let mut query = world.query::<(&Transform, &Name)>();
        for (transform, name) in query.iter(&world) {
            match name.as_str() {
                "Origin" => assert_eq!(transform.translation.x, 0.0),
                "Positive" => assert_eq!(transform.translation.x, 6.0), // 5.0 + 1.0
                "Negative" => assert_eq!(transform.translation.x, -5.0),
                _ => panic!("Unexpected entity name: {}", name.as_str()),
            }
        }
    }

    #[test]
    fn bundle_trait_implementation() {
        let mut world = World::new();
        
        // Test that CoreBundle implements Bundle correctly
        let entity = world.spawn(CoreBundle::new("Bundle Test")).id();
        
        // Should be able to access both components
        let entity_ref = world.entity(entity);
        assert!(entity_ref.contains::<Transform>());
        assert!(entity_ref.contains::<Name>());
        
        let transform = entity_ref.get::<Transform>().unwrap();
        let name = entity_ref.get::<Name>().unwrap();
        
        assert_eq!(transform, &Transform::default());
        assert_eq!(name.as_str(), "Bundle Test");
    }

    #[test]
    fn clone_and_equality() {
        let bundle1 = CoreBundle::with_position("Test", Vec3::new(1.0, 2.0, 3.0));
        let bundle2 = bundle1.clone();
        
        assert_eq!(bundle1, bundle2);
        assert_eq!(bundle1.name(), bundle2.name());
        assert_eq!(bundle1.transform, bundle2.transform);
    }
}
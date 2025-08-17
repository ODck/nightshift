/// Represents an entity's position, orientation, and scale in 3D space.
///
/// This component is intended for use with ECS queries and systems.
/// 
/// # Fields
/// - `translation`: Position in world space.
/// - `rotation`: Orientation as a quaternion.
/// - `scale`: Non-uniform scale vector.
///
/// # Example
/// ```
/// use engine_core::Transform;
/// let t = Transform::default();
/// ```

use glam::{Vec3, Quat};
use bevy_ecs::component::Component;

#[derive(Debug, Clone, PartialEq, Component)]
pub struct Transform {
    /// Position in world space.
    pub translation: Vec3,
    /// Orientation as a quaternion.
    pub rotation: Quat,
    /// Non-uniform scale.
    pub scale: Vec3,
}

impl Default for Transform {
    fn default() -> Self {
        Self {
            translation: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        }
    }
}

/// Linear velocity in 3D space.
#[derive(Debug, Clone, PartialEq, Default, Component)]
pub struct Velocity {
    pub linear: Vec3,
}

/// Tag component for identifying entities.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Component)]
pub struct Tag(pub &'static str);

#[cfg(test)]
mod tests {
    use super::*;
    use bevy_ecs::world::World;

    #[test]
    fn spawn_and_query_transform_velocity() {
        let mut world = World::new();
        let _entity = world.spawn((Transform::default(), Velocity::default())).id();
        let mut query = world.query::<(&Transform, &Velocity)>();
        let mut found = false;
        for (transform, velocity) in query.iter(&world) {
            assert_eq!(transform, &Transform::default());
            assert_eq!(velocity, &Velocity::default());
            found = true;
        }
        assert!(found);
    }

    #[test]
    fn add_and_remove_tag() {
        let mut world = World::new();
        let entity = world.spawn((Tag("player"),)).id();
        let mut query = world.query::<&Tag>();
        let tags: Vec<_> = query.iter(&world).map(|tag| tag.0).collect();
        assert_eq!(tags, vec!["player"]);
        world.entity_mut(entity).remove::<Tag>();
        let tags: Vec<_> = query.iter(&world).map(|tag| tag.0).collect();
        assert!(tags.is_empty());
    }
}
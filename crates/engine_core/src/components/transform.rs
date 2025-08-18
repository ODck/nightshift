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

use glam::{Mat4, Quat, Vec3};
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
impl Transform {
    /// Creates a new transform with specified translation, rotation, and scale.
    ///
    /// # Arguments
    /// * `translation` - World position vector
    /// * `rotation` - Rotation quaternion
    /// * `scale` - Scale vector
    ///
    /// # How it interacts with the world
    /// Direct creation for precise transform setup, commonly used by systems
    /// that need specific spatial arrangements.
    pub fn new(translation: Vec3, rotation: Quat, scale: Vec3) -> Self {
        Self {
            translation,
            rotation,
            scale,
        }
    }

    /// Creates a transform with only translation set.
    ///
    /// # Arguments
    /// * `translation` - World position vector
    ///
    /// # Returns
    /// Transform with specified translation, identity rotation and unit scale
    pub fn from_translation(translation: Vec3) -> Self {
        Self {
            translation,
            ..Default::default()
        }
    }

    /// Creates a transform with only rotation set.
    ///
    /// # Arguments
    /// * `rotation` - Rotation quaternion
    ///
    /// # Returns
    /// Transform with specified rotation, zero translation and unit scale
    pub fn from_rotation(rotation: Quat) -> Self {
        Self {
            rotation,
            ..Default::default()
        }
    }

    /// Creates a transform with only scale set.
    ///
    /// # Arguments
    /// * `scale` - Scale vector
    ///
    /// # Returns
    /// Transform with specified scale, zero translation and identity rotation
    pub fn from_scale(scale: Vec3) -> Self {
        Self {
            scale,
            ..Default::default()
        }
    }

    /// Gets Euler angles from rotation quaternion.
    ///
    /// # Returns
    /// Tuple of (pitch, yaw, roll) angles in radians
    ///
    /// # How it interacts with the world
    /// Conversion for editor UI display, as Euler angles are more intuitive
    /// for users than quaternions while maintaining internal stability.
    pub fn euler_angles(&self) -> (f32, f32, f32) {
        self.rotation.to_euler(glam::EulerRot::XYZ)
    }

    /// Gets Euler angles in degrees.
    ///
    /// # Returns
    /// Tuple of (pitch, yaw, roll) angles in degrees
    pub fn euler_angles_degrees(&self) -> (f32, f32, f32) {
        let (x, y, z) = self.euler_angles();
        (x.to_degrees(), y.to_degrees(), z.to_degrees())
    }

    /// Sets rotation from Euler angles in radians.
    ///
    /// # Arguments
    /// * `x` - Rotation around X axis (pitch)
    /// * `y` - Rotation around Y axis (yaw)  
    /// * `z` - Rotation around Z axis (roll)
    pub fn set_rotation_euler(&mut self, x: f32, y: f32, z: f32) {
        self.rotation = Quat::from_euler(glam::EulerRot::XYZ, x, y, z);
    }

    /// Computes the transformation matrix.
    ///
    /// # Returns
    /// 4x4 transformation matrix for rendering and physics
    ///
    /// # How it interacts with the world
    /// Matrix computation for rendering pipeline shader uniforms
    /// and physics rigid body world transforms.
    pub fn compute_matrix(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.rotation, self.translation)
    }

    /// Translates the position by the given offset.
    ///
    /// # Arguments
    /// * `offset` - Translation vector to add to current position
    pub fn translate(&mut self, offset: Vec3) {
        self.translation += offset;
    }

    /// Rotates by the given quaternion.
    ///
    /// # Arguments
    /// * `rotation` - Rotation quaternion to combine with current rotation
    pub fn rotate(&mut self, rotation: Quat) {
        self.rotation = rotation * self.rotation;
    }

    /// Scales by the given factor.
    ///
    /// # Arguments
    /// * `scale_factor` - Scale factor to multiply with current scale
    pub fn scale(&mut self, scale_factor: Vec3) {
        self.scale *= scale_factor;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transform_euler_conversion() {
        let mut transform = Transform::default();
        transform.set_rotation_euler(0.1, 0.2, 0.3);
        
        let (x, y, z) = transform.euler_angles();
        assert!((x - 0.1).abs() < 0.001);
        assert!((y - 0.2).abs() < 0.001);
        assert!((z - 0.3).abs() < 0.001);
    }

    #[test]
    fn transform_matrix_computation() {
        let transform = Transform::new(
            Vec3::new(1.0, 2.0, 3.0),
            Quat::IDENTITY,
            Vec3::ONE
        );
        
        let matrix = transform.compute_matrix();
        let expected = Mat4::from_translation(Vec3::new(1.0, 2.0, 3.0));
        
        // Compare translation column
        assert!((matrix.w_axis.x - expected.w_axis.x).abs() < 0.001);
        assert!((matrix.w_axis.y - expected.w_axis.y).abs() < 0.001);
        assert!((matrix.w_axis.z - expected.w_axis.z).abs() < 0.001);
    }
}
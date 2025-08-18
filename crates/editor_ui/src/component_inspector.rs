//! Generic component inspection system for the Nightshift editor.
//!
//! # How UI widgets connect to engine state
//! This system provides a generic way to inspect and edit any component type
//! without the engine core needing to know about UI concerns:
//! - Components provide only data structure and metadata
//! - Editor provides the rendering and interaction logic
//! - Changes are queued through command system for safe application

use crate::{EditorState, editor_commands::{EditorCommand, ComponentType, ComponentUpdate}};
use engine_core::components::{Transform, Name, Velocity, ComponentMetadataRegistry};
use engine_core::app::Core;
use bevy_ecs::{entity::Entity, world::World};
use std::any::{Any, TypeId};
use std::collections::HashMap;

/// Generic component inspector that can render any registered component type.
///
/// # How UI widgets connect to engine state
/// This inspector system bridges between the ECS world and the editor UI:
/// - Queries component data from the ECS world
/// - Renders component-specific UI based on registered inspectors
/// - Queues component updates through the command system
/// - Maintains separation between engine logic and UI concerns
///
/// # Example: Using the component inspector
/// ```rust
/// use editor_ui::component_inspector::ComponentInspector;
/// use engine_core::components::ComponentMetadataRegistry;
///
/// let mut inspector = ComponentInspector::new();
/// inspector.register_default_inspectors();
/// 
/// // Inspector can now render Transform, Name, and other registered components
/// inspector.inspect_entity(ui, entity, app, editor_state);
/// ```
pub struct ComponentInspector {
    /// Registry of component metadata for display information
    metadata_registry: ComponentMetadataRegistry,
    /// Map of component-specific inspection functions
    inspectors: HashMap<TypeId, Box<dyn ComponentInspectorFn>>,
}

/// Trait for component-specific inspection functions.
///
/// # How UI widgets connect to engine state
/// This trait allows each component type to define its own UI rendering
/// while maintaining type safety and avoiding coupling to engine core.
trait ComponentInspectorFn: Send + Sync {
    /// Renders the component inspection UI.
    ///
    /// # Arguments
    /// * `component` - Type-erased component reference
    /// * `ui` - egui UI context for rendering
    /// * `entity` - Entity that owns the component
    /// * `editor_state` - Editor state for queuing commands
    ///
    /// # Returns
    /// `true` if the component was modified, `false` otherwise
    fn inspect(
        &self,
        component: &dyn Any,
        ui: &mut egui::Ui,
        entity: Entity,
        editor_state: &mut EditorState,
    ) -> bool;
}

/// Generic implementation for specific component types.
struct TypedComponentInspector<T, F> {
    /// Component-specific inspection function
    inspect_fn: F,
    /// Phantom data for type information
    _phantom: std::marker::PhantomData<T>,
}

impl<T, F> ComponentInspectorFn for TypedComponentInspector<T, F>
where
    T: 'static,
    F: Fn(&T, &mut egui::Ui, Entity, &mut EditorState) -> bool + Send + Sync,
{
    fn inspect(
        &self,
        component: &dyn Any,
        ui: &mut egui::Ui,
        entity: Entity,
        editor_state: &mut EditorState,
    ) -> bool {
        if let Some(typed_component) = component.downcast_ref::<T>() {
            (self.inspect_fn)(typed_component, ui, entity, editor_state)
        } else {
            false
        }
    }
}

impl ComponentInspector {
    /// Creates a new component inspector with empty registries.
    pub fn new() -> Self {
        Self {
            metadata_registry: ComponentMetadataRegistry::new(),
            inspectors: HashMap::new(),
        }
    }

    /// Creates a component inspector with default core component inspectors.
    ///
    /// # How UI widgets connect to engine state
    /// Provides ready-to-use inspectors for core engine components,
    /// enabling immediate editor functionality for Transform, Name, etc.
    pub fn with_defaults() -> Self {
        let mut inspector = Self::new();
        inspector.register_default_inspectors();
        inspector
    }

    /// Registers a component type with its inspection function.
    ///
    /// # Type Parameters
    /// * `T` - Component type to register
    /// * `F` - Inspection function type
    ///
    /// # Arguments
    /// * `metadata` - Component metadata for display
    /// * `inspect_fn` - Function to render component UI
    ///
    /// # How UI widgets connect to engine state
    /// This registration enables the inspector to render custom component types
    /// with their own specific UI layouts and interaction patterns.
    ///
    /// # Example: Registering a custom component inspector
    /// ```rust
    /// use engine_core::components::ComponentMetadata;
    /// 
    /// inspector.register::<Health>(
    ///     ComponentMetadata::new("Health")
    ///         .with_description("Entity health points")
    ///         .with_icon("❤️"),
    ///     |health, ui, entity, editor_state| {
    ///         let mut changed = false;
    ///         let mut new_health = health.clone();
    ///         
    ///         ui.label("Health:");
    ///         changed |= ui.add(egui::Slider::new(&mut new_health.current, 0.0..=new_health.max)).changed();
    ///         
    ///         if changed {
    ///             // Queue update through command system
    ///             editor_state.command_queue_mut().enqueue(
    ///                 EditorCommand::UpdateComponent { entity, update: /* ... */ }
    ///             );
    ///         }
    ///         changed
    ///     }
    /// );
    /// ```
    pub fn register<T, F>(
        &mut self,
        metadata: engine_core::components::ComponentMetadata,
        inspect_fn: F,
    ) where
        T: 'static,
        F: Fn(&T, &mut egui::Ui, Entity, &mut EditorState) -> bool + Send + Sync + 'static,
    {
        self.metadata_registry.register::<T>(metadata);
        self.inspectors.insert(
            TypeId::of::<T>(),
            Box::new(TypedComponentInspector {
                inspect_fn,
                _phantom: std::marker::PhantomData,
            }),
        );
    }

    /// Registers default inspectors for core engine components.
    ///
    /// # How UI widgets connect to engine state
    /// Sets up standard UI for Transform, Name, and Velocity components,
    /// providing immediate editor functionality for spatial entities.
    pub fn register_default_inspectors(&mut self) {
        use engine_core::components::ComponentMetadata;

        // Register Transform inspector
        self.register::<Transform, _>(
            ComponentMetadata::new("Transform")
                .with_description("Position, rotation, and scale in 3D space")
                .with_icon("🔧")
                .removable(false)
                .with_category("Spatial"),
            Self::inspect_transform,
        );

        // Register Name inspector
        self.register::<Name, _>(
            ComponentMetadata::new("Name")
                .with_description("Human-readable entity identifier")
                .with_icon("📝")
                .removable(true)
                .with_category("Identity"),
            Self::inspect_name,
        );

        // Register Velocity inspector
        self.register::<Velocity, _>(
            ComponentMetadata::new("Velocity")
                .with_description("Linear motion in 3D space")
                .with_icon("🏃")
                .removable(true)
                .with_category("Physics"),
            Self::inspect_velocity,
        );
    }

    /// Inspects all components on an entity.
    ///
    /// # Arguments
    /// * `ui` - egui UI context
    /// * `entity` - Entity to inspect
    /// * `app` - Core app for component queries
    /// * `editor_state` - Editor state for command queuing
    ///
    /// # How UI widgets connect to engine state
    /// This method queries the ECS world for component data and renders
    /// appropriate UI for each component using registered inspectors.
    pub fn inspect_entity(
        &self,
        ui: &mut egui::Ui,
        entity: Entity,
        app: &Core,
        editor_state: &mut EditorState,
    ) {
        if let Ok(entity_ref) = app.world().get_entity(entity) {
            ui.heading("Components:");
            ui.separator();

            let mut any_changes = false;

            // Inspect Transform component
            if let Some(transform) = entity_ref.get::<Transform>() {
                if let Some(inspector) = self.inspectors.get(&TypeId::of::<Transform>()) {
                    ui.group(|ui| {
                        if let Some(metadata) = self.metadata_registry.get::<Transform>() {
                            self.draw_component_header(ui, metadata, entity, editor_state);
                        }
                        any_changes |= inspector.inspect(transform, ui, entity, editor_state);
                    });
                    ui.separator();
                }
            } else {
                self.draw_missing_component::<Transform>(ui, entity, editor_state);
            }

            // Inspect Name component
            if let Some(name) = entity_ref.get::<Name>() {
                if let Some(inspector) = self.inspectors.get(&TypeId::of::<Name>()) {
                    ui.group(|ui| {
                        if let Some(metadata) = self.metadata_registry.get::<Name>() {
                            self.draw_component_header(ui, metadata, entity, editor_state);
                        }
                        any_changes |= inspector.inspect(name, ui, entity, editor_state);
                    });
                    ui.separator();
                }
            } else {
                self.draw_missing_component::<Name>(ui, entity, editor_state);
            }

            // Inspect Velocity component
            if let Some(velocity) = entity_ref.get::<Velocity>() {
                if let Some(inspector) = self.inspectors.get(&TypeId::of::<Velocity>()) {
                    ui.group(|ui| {
                        if let Some(metadata) = self.metadata_registry.get::<Velocity>() {
                            self.draw_component_header(ui, metadata, entity, editor_state);
                        }
                        any_changes |= inspector.inspect(velocity, ui, entity, editor_state);
                    });
                    ui.separator();
                }
            } else {
                self.draw_missing_component::<Velocity>(ui, entity, editor_state);
            }

            // Component management section
            self.draw_component_management(ui, entity, editor_state);

            if any_changes {
                ui.small("⚠️ Changes will be applied after UI rendering");
            }
        } else {
            ui.colored_label(egui::Color32::RED, "⚠️ Entity not found in world");
        }
    }

    /// Draws component header with metadata and actions.
    fn draw_component_header(
        &self,
        ui: &mut egui::Ui,
        metadata: &engine_core::components::ComponentMetadata,
        entity: Entity,
        editor_state: &mut EditorState,
    ) {
        ui.horizontal(|ui| {
            // Component name with icon
            let icon = metadata.icon.unwrap_or("🔧");
            ui.label(format!("{} {}", icon, metadata.name));

            if let Some(description) = metadata.description {
                ui.small(format!("({})", description));
            }

            // Component actions
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if metadata.removable {
                    if ui.small_button("🗑").on_hover_text("Remove component").clicked() {
                        // Queue component removal
                        let component_type = match metadata.name {
                            "Transform" => ComponentType::Transform,
                            "Name" => ComponentType::Name,
                            _ => ComponentType::Custom(metadata.name.to_string()),
                        };
                        editor_state.command_queue_mut().enqueue(
                            EditorCommand::RemoveComponent { entity, component_type }
                        );
                    }
                }
            });
        });
        ui.separator();
    }

    /// Draws UI for missing component with add option.
    fn draw_missing_component<T: 'static>(
        &self,
        ui: &mut egui::Ui,
        entity: Entity,
        editor_state: &mut EditorState,
    ) {
        if let Some(metadata) = self.metadata_registry.get::<T>() {
            ui.horizontal(|ui| {
                let icon = metadata.icon.unwrap_or("❌");
                ui.label(format!("{} {}: Not present", icon, metadata.name));
                
                if ui.button("➕ Add").clicked() {
                    let component_type = match metadata.name {
                        "Transform" => ComponentType::Transform,
                        "Name" => ComponentType::Name,
                        _ => ComponentType::Custom(metadata.name.to_string()),
                    };
                    editor_state.command_queue_mut().enqueue(
                        EditorCommand::AddComponent { entity, component_type }
                    );
                }
            });
            ui.separator();
        }
    }

    /// Draws component management controls.
    fn draw_component_management(
        &self,
        ui: &mut egui::Ui,
        entity: Entity,
        editor_state: &mut EditorState,
    ) {
        ui.horizontal(|ui| {
            ui.label("Add Component:");
            
            egui::ComboBox::from_label("Type")
                .selected_text("Select...")
                .show_ui(ui, |ui| {
                    for (type_id, metadata) in self.metadata_registry.all_metadata() {
                        let icon = metadata.icon.unwrap_or("🔧");
                        let label = format!("{} {}", icon, metadata.name);
                        
                        if ui.selectable_label(false, label).clicked() {
                            let component_type = match metadata.name {
                                "Transform" => ComponentType::Transform,
                                "Name" => ComponentType::Name,
                                _ => ComponentType::Custom(metadata.name.to_string()),
                            };
                            editor_state.command_queue_mut().enqueue(
                                EditorCommand::AddComponent { entity, component_type }
                            );
                        }
                    }
                });
        });
    }

    // Component-specific inspection functions
    
    /// Inspects Transform component with position, rotation, and scale controls.
    fn inspect_transform(
        transform: &Transform,
        ui: &mut egui::Ui,
        entity: Entity,
        editor_state: &mut EditorState,
    ) -> bool {
        let mut changed = false;
        let mut new_transform = transform.clone();

        // Position editing
        ui.label("Position:");
        ui.horizontal(|ui| {
            ui.label("X:");
            changed |= ui.add(egui::DragValue::new(&mut new_transform.translation.x).speed(0.1)).changed();
            ui.label("Y:");
            changed |= ui.add(egui::DragValue::new(&mut new_transform.translation.y).speed(0.1)).changed();
            ui.label("Z:");
            changed |= ui.add(egui::DragValue::new(&mut new_transform.translation.z).speed(0.1)).changed();
        });

        // Rotation editing (using Euler angles for user convenience)
        ui.label("Rotation (degrees):");
        let (mut euler_x, mut euler_y, mut euler_z) = transform.euler_angles_degrees();
        let mut rotation_changed = false;

        ui.horizontal(|ui| {
            ui.label("X:");
            rotation_changed |= ui.add(egui::DragValue::new(&mut euler_x).speed(1.0)).changed();
            ui.label("Y:");
            rotation_changed |= ui.add(egui::DragValue::new(&mut euler_y).speed(1.0)).changed();
            ui.label("Z:");
            rotation_changed |= ui.add(egui::DragValue::new(&mut euler_z).speed(1.0)).changed();
        });

        if rotation_changed {
            new_transform.set_rotation_euler(
                euler_x.to_radians(),
                euler_y.to_radians(),
                euler_z.to_radians(),
            );
            changed = true;
        }

        // Scale editing
        ui.label("Scale:");
        ui.horizontal(|ui| {
            ui.label("X:");
            changed |= ui.add(egui::DragValue::new(&mut new_transform.scale.x)
                .speed(0.01).clamp_range(0.001..=100.0)).changed();
            ui.label("Y:");
            changed |= ui.add(egui::DragValue::new(&mut new_transform.scale.y)
                .speed(0.01).clamp_range(0.001..=100.0)).changed();
            ui.label("Z:");
            changed |= ui.add(egui::DragValue::new(&mut new_transform.scale.z)
                .speed(0.01).clamp_range(0.001..=100.0)).changed();
        });

        // Utility buttons
        ui.horizontal(|ui| {
            if ui.button("Reset Transform").clicked() {
                new_transform = Transform::default();
                changed = true;
            }
            if ui.button("Uniform Scale").clicked() {
                let uniform = (new_transform.scale.x + new_transform.scale.y + new_transform.scale.z) / 3.0;
                new_transform.scale = glam::Vec3::splat(uniform);
                changed = true;
            }
        });

        if changed {
            editor_state.command_queue_mut().enqueue(
                EditorCommand::UpdateComponent {
                    entity,
                    update: ComponentUpdate::Transform {
                        position: Some(new_transform.translation),
                        rotation: Some(new_transform.rotation),
                        scale: Some(new_transform.scale),
                    },
                }
            );
        }

        changed
    }

    /// Inspects Name component with editable text field.
    fn inspect_name(
        name: &Name,
        ui: &mut egui::Ui,
        entity: Entity,
        editor_state: &mut EditorState,
    ) -> bool {
        let mut changed = false;
        let mut name_text = name.as_str().to_string();

        ui.label("Name:");
        let response = ui.text_edit_singleline(&mut name_text);

        if response.changed() && !name_text.trim().is_empty() {
            editor_state.command_queue_mut().enqueue(
                EditorCommand::UpdateComponent {
                    entity,
                    update: ComponentUpdate::Name {
                        name: name_text.trim().to_string(),
                    },
                }
            );
            changed = true;
        }

        if name_text.trim().is_empty() {
            ui.colored_label(egui::Color32::RED, "⚠️ Name cannot be empty");
        }

        ui.small(format!("Length: {}", name.len()));

        changed
    }

    /// Inspects Velocity component with vector controls.
    fn inspect_velocity(
        velocity: &Velocity,
        ui: &mut egui::Ui,
        entity: Entity,
        editor_state: &mut EditorState,
    ) -> bool {
        let mut changed = false;
        let mut new_velocity = velocity.clone();

        ui.label("Linear Velocity:");
        ui.horizontal(|ui| {
            ui.label("X:");
            changed |= ui.add(egui::DragValue::new(&mut new_velocity.linear.x).speed(0.1)).changed();
            ui.label("Y:");
            changed |= ui.add(egui::DragValue::new(&mut new_velocity.linear.y).speed(0.1)).changed();
            ui.label("Z:");
            changed |= ui.add(egui::DragValue::new(&mut new_velocity.linear.z).speed(0.1)).changed();
        });

        let speed = new_velocity.linear.length();
        ui.label(format!("Speed: {:.2} units/s", speed));

        if ui.button("Stop").clicked() {
            new_velocity.linear = glam::Vec3::ZERO;
            changed = true;
        }

        if changed {
            // Note: This would need a corresponding ComponentUpdate variant for Velocity
            // For now, we'll show how it would work conceptually
            println!("Would update velocity to: {:?}", new_velocity.linear);
        }

        changed
    }
}

impl Default for ComponentInspector {
    fn default() -> Self {
        Self::with_defaults()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use engine_core::components::ComponentMetadata;

    #[test]
    fn component_inspector_creation() {
        let inspector = ComponentInspector::new();
        assert!(inspector.inspectors.is_empty());
        
        let default_inspector = ComponentInspector::with_defaults();
        assert!(!default_inspector.inspectors.is_empty());
    }

    #[test]
    fn component_inspector_registration() {
        let mut inspector = ComponentInspector::new();
        
        inspector.register::<Transform, _>(
            ComponentMetadata::new("Transform").with_icon("🔧"),
            |_transform, _ui, _entity, _editor_state| false
        );
        
        assert!(inspector.inspectors.contains_key(&TypeId::of::<Transform>()));
        assert!(inspector.metadata_registry.get::<Transform>().is_some());
    }

    #[test]
    fn metadata_registry_access() {
        let inspector = ComponentInspector::with_defaults();
        
        let transform_meta = inspector.metadata_registry.get::<Transform>();
        assert!(transform_meta.is_some());
        assert_eq!(transform_meta.unwrap().name, "Transform");
        
        let name_meta = inspector.metadata_registry.get::<Name>();
        assert!(name_meta.is_some());
        assert_eq!(name_meta.unwrap().name, "Name");
    }
}
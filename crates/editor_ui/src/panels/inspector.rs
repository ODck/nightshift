//! Entity inspector panel for component editing in Nightshift editor.
//!
//! # How UI widgets connect to engine state
//! This panel provides comprehensive entity inspection and component management:
//! - Metadata-driven component discovery and rendering
//! - Real-time component editing with command queue integration
//! - Generic component inspection system for extensible UI
//! - Safe ECS interaction through read-only queries and command queueing

use crate::{EditorPanel, EditorState};
use engine_core::app::Core;
use engine_core::components::{Transform, Name};
use bevy_ecs::{entity::Entity, component::ComponentId};
use std::any::TypeId;
use std::collections::HashMap;

/// Inspector panel for viewing and editing entity components.
///
/// # How UI widgets connect to engine state
/// The inspector panel serves as the primary interface for entity modification:
/// - **Metadata-Driven UI**: Uses component metadata from Core to render appropriate editors
/// - **Dynamic Discovery**: Automatically finds all components on selected entities
/// - **Type-Safe Editing**: Component-specific editors with proper validation
/// - **Command Integration**: All changes queued through command system for safe application
/// - **Plugin Extensible**: New component types automatically appear when metadata is registered
///
/// # Example: Inspector automatically adapting to new component types
/// ```rust
/// // When a plugin registers new component metadata in Core:
/// app.register_component_metadata::<Health>(
///     ComponentMetadata::new("Health").with_icon("❤️")
/// );
/// 
/// // Inspector automatically displays Health components with appropriate UI
/// inspector.draw(ui, app, editor_state);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct InspectorPanel {
    /// Panel title for display
    title: String,
    /// Whether to show debug information
    show_debug_info: bool,
    /// Whether to show advanced component editing options
    show_advanced: bool,
    /// Map of known component types to their TypeIds for efficient lookup
    known_component_types: HashMap<ComponentId, TypeId>,
    /// Cache validity flag to prevent unnecessary rebuilds
    cache_valid: bool,
}

impl InspectorPanel {
    /// Creates a new inspector panel with default configuration.
    ///
    /// # How UI widgets connect to engine state
    /// Initializes the inspector to automatically discover and render components
    /// based on metadata registered in the Core app's component registry.
    pub fn new() -> Self {
        Self {
            title: "Inspector".to_string(),
            show_debug_info: false,
            show_advanced: false,
            known_component_types: HashMap::new(),
            cache_valid: false,
        }
    }

    /// Creates an inspector panel with custom title.
    ///
    /// # Arguments
    /// * `title` - Custom title for the panel header
    pub fn with_title(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            show_debug_info: false,
            show_advanced: false,
            known_component_types: HashMap::new(),
            cache_valid: false,
        }
    }

    /// Enables debug information display.
    ///
    /// # Arguments
    /// * `show_debug` - Whether to show entity IDs, component counts, etc.
    pub fn with_debug_info(mut self, show_debug: bool) -> Self {
        self.show_debug_info = show_debug;
        self
    }

    /// Enables advanced editing options.
    ///
    /// # Arguments
    /// * `show_advanced` - Whether to show advanced component editing features
    pub fn with_advanced_options(mut self, show_advanced: bool) -> Self {
        self.show_advanced = show_advanced;
        self
    }

    /// Updates the known component types cache from the world if needed.
    ///
    /// # How UI widgets connect to engine state
    /// Builds a mapping from ComponentId to TypeId for efficient component
    /// type lookup during UI rendering, using the ECS world's component registry.
    /// Only rebuilds cache when invalid to prevent unnecessary work each frame.
    fn ensure_component_type_cache(&mut self, app: &Core) {
        // Only rebuild cache if it's invalid
        if self.cache_valid {
            return;
        }

        self.known_component_types.clear();
        
        // Get all registered component types from the ECS world
        let components = app.world().components();
        
        // Collect component IDs from all archetypes in the world
        let mut component_ids = std::collections::HashSet::new();
        
        for archetype in app.world().archetypes().iter() {
            for component_id in archetype.components() {
                component_ids.insert(component_id);
            }
        }
        
        // Build the type mapping for known components
        for component_id in component_ids {
            if let Some(component_info) = components.get_info(component_id) {
                if let Some(type_id) = component_info.type_id() {
                    self.known_component_types.insert(component_id, type_id);
                }
            }
        }
        
        self.cache_valid = true;
    }

    /// Invalidates the component type cache to force refresh.
    ///
    /// # How UI widgets connect to engine state
    /// Called when component types might have changed (e.g., plugin registration)
    /// to ensure the inspector discovers new component types.
    pub fn invalidate_cache(&mut self) {
        self.cache_valid = false;
    }

    /// Draws entity information section with metadata-driven display.
    ///
    /// # Arguments
    /// * `ui` - egui UI context
    /// * `entity` - Entity to display information for
    /// * `app` - Core app for entity queries and metadata access
    /// * `editor_state` - Editor state for additional information
    ///
    /// # How UI widgets connect to engine state
    /// Queries entity archetype from ECS world and displays component count
    /// and validation status, providing real-time feedback about entity state.
    fn draw_entity_info(&self, ui: &mut egui::Ui, entity: Entity, app: &Core, _editor_state: &EditorState) {
        ui.group(|ui| {
            ui.horizontal(|ui| {
                ui.label("📋 Entity Information");
                
                if self.show_debug_info {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.small_button("🐛").on_hover_text("Debug info enabled");
                    });
                }
            });
            
            ui.separator();
            
            // Basic entity information
            ui.horizontal(|ui| {
                ui.label("Entity ID:");
                ui.code(format!("{:?}", entity));
            });
            
            // Entity validation and component count
            if let Ok(entity_ref) = app.world().get_entity(entity) {
                ui.horizontal(|ui| {
                    ui.label("Status:");
                    ui.colored_label(egui::Color32::GREEN, "✅ Valid");
                });
                
                let archetype = entity_ref.archetype();
                let component_count = archetype.components().count();
                ui.horizontal(|ui| {
                    ui.label("Components:");
                    ui.label(format!("{}", component_count));
                });
                
                // Show archetype info in debug mode
                if self.show_debug_info {
                    ui.separator();
                    ui.small("Debug Information:");
                    ui.small(format!("Archetype ID: {:?}", archetype.id()));
                    ui.small(format!("Location: {:?}", entity_ref.location()));
                    
                    // List all component types
                    ui.small("Components by ID:");
                    for component_id in archetype.components() {
                        if let Some(info) = app.world().components().get_info(component_id) {
                            ui.small(format!("  • {} (ID: {:?})", info.name(), component_id));
                        }
                    }
                }
            } else {
                ui.horizontal(|ui| {
                    ui.label("Status:");
                    ui.colored_label(egui::Color32::RED, "❌ Invalid");
                });
            }
        });
    }

    /// Draws all components on an entity using metadata-driven rendering.
    ///
    /// # Arguments
    /// * `ui` - egui UI context for widget rendering
    /// * `entity` - Entity whose components to inspect
    /// * `app` - Core app for component access and metadata registry
    /// * `editor_state` - Editor state for command queuing
    ///
    /// # How UI widgets connect to engine state
    /// This method demonstrates the complete metadata-driven component inspection pipeline:
    ///
    /// ## Component Discovery
    /// ```rust
    /// // Get entity archetype from ECS world
    /// let archetype = entity_ref.archetype();
    /// for component_id in archetype.components() {
    ///     // Look up component metadata from Core registry
    ///     if let Some(metadata) = app.component_metadata().get_by_id(type_id) {
    ///         // Render component UI based on metadata
    ///     }
    /// }
    /// ```
    ///
    /// ## Type-Specific Rendering
    /// ```rust
    /// // Use metadata to determine rendering approach
    /// match metadata.name {
    ///     "Transform" => self.draw_transform_component(ui, transform, entity, editor_state),
    ///     "Name" => self.draw_name_component(ui, name, entity, editor_state),
    ///     _ => self.draw_generic_component(ui, metadata, entity, editor_state),
    /// }
    /// ```
    fn draw_entity_components(&mut self, ui: &mut egui::Ui, entity: Entity, app: &Core, editor_state: &mut EditorState) {
        // Ensure component type cache is valid (but don't rebuild unnecessarily)
        self.ensure_component_type_cache(app);
        
        if let Ok(entity_ref) = app.world().get_entity(entity) {
            let archetype = entity_ref.archetype();
            let component_ids: Vec<ComponentId> = archetype.components().collect();
            
            if component_ids.is_empty() {
                ui.colored_label(egui::Color32::GRAY, "No components on this entity");
                return;
            }
            
            ui.label(format!("📦 Components ({})", component_ids.len()));
            ui.separator();
            
            // Instead of grouping by category (which causes flickering), 
            // render components directly in a stable order
            self.draw_components_stable_order(ui, entity, &component_ids, app, editor_state);
            
        } else {
            ui.colored_label(egui::Color32::RED, "⚠️ Cannot access entity components");
        }
    }

    /// Draws components in a stable order to prevent flickering.
    ///
    /// # How UI widgets connect to engine state
    /// Renders components in a predictable order based on component type priority
    /// rather than dynamic categorization that can cause UI flickering.
    fn draw_components_stable_order(
        &self,
        ui: &mut egui::Ui,
        entity: Entity,
        component_ids: &[ComponentId],
        app: &Core,
        editor_state: &mut EditorState,
    ) {
        // Define stable component rendering order
        let core_component_order = ["Transform", "Name"];
        
        // Render core components first in defined order
        for component_name in &core_component_order {
            for &component_id in component_ids {
                if let Some(type_id) = self.known_component_types.get(&component_id) {
                    if let Some(metadata) = app.component_metadata().get_by_id(*type_id) {
                        if metadata.name == *component_name {
                            self.draw_component_by_id(ui, entity, component_id, app, editor_state);
                        }
                    }
                }
            }
        }
        
        // Render remaining components
        for &component_id in component_ids {
            if let Some(type_id) = self.known_component_types.get(&component_id) {
                if let Some(metadata) = app.component_metadata().get_by_id(*type_id) {
                    // Skip components already rendered in the core order
                    if !core_component_order.contains(&metadata.name) {
                        self.draw_component_by_id(ui, entity, component_id, app, editor_state);
                    }
                } else {
                    // Render unknown components with metadata
                    self.draw_component_by_id(ui, entity, component_id, app, editor_state);
                }
            } else {
                // Render completely unknown components
                self.draw_component_by_id(ui, entity, component_id, app, editor_state);
            }
        }
    }

    /// Draws a single component by its ComponentId using metadata.
    ///
    /// # How UI widgets connect to engine state
    /// Uses the component metadata registry to determine how to render each
    /// component type, falling back to generic display for unknown types.
    fn draw_component_by_id(
        &self,
        ui: &mut egui::Ui,
        entity: Entity,
        component_id: ComponentId,
        app: &Core,
        editor_state: &mut EditorState,
    ) {
        // Get component type information
        let component_info = app.world().components().get_info(component_id);
        let type_id = component_info.and_then(|info| info.type_id());
        
        // Get metadata for this component type
        let metadata = type_id.and_then(|tid| app.component_metadata().get_by_id(tid));
        
        ui.group(|ui| {
            // Component header with metadata
            self.draw_component_header(ui, metadata, component_info, entity, editor_state);
            
            // Component-specific content based on metadata and type
            if let Some(metadata) = metadata {
                match metadata.name {
                    "Transform" => {
                        if let Some(transform) = app.world().get::<Transform>(entity) {
                            self.draw_transform_component(ui, transform, entity, editor_state);
                        }
                    },
                    "Name" => {
                        if let Some(name) = app.world().get::<Name>(entity) {
                            self.draw_name_component(ui, name, entity, editor_state);
                        }
                    },
                    _ => {
                        self.draw_generic_component(ui, metadata, component_info, entity);
                    }
                }
            } else {
                self.draw_unknown_component(ui, component_info, entity);
            }
        });
        
        ui.separator();
    }

    /// Draws component header with metadata information and actions.
    ///
    /// # How UI widgets connect to engine state
    /// Uses component metadata to display appropriate icons, descriptions,
    /// and available actions (like component removal).
    fn draw_component_header(
        &self,
        ui: &mut egui::Ui,
        metadata: Option<&engine_core::components::ComponentMetadata>,
        component_info: Option<&bevy_ecs::component::ComponentInfo>,
        entity: Entity,
        editor_state: &mut EditorState,
    ) {
        ui.horizontal(|ui| {
            if let Some(metadata) = metadata {
                // Component name with icon from metadata
                let icon = metadata.icon.unwrap_or("🔧");
                ui.label(format!("{} {}", icon, metadata.name));
                
                if let Some(description) = metadata.description {
                    ui.small(format!("({})", description));
                }
                
                // Component actions based on metadata
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if metadata.removable {
                        if ui.small_button("🗑").on_hover_text("Remove component").clicked() {
                            // Queue component removal command
                            let component_type = match metadata.name {
                                "Transform" => crate::editor_commands::ComponentType::Transform,
                                "Name" => crate::editor_commands::ComponentType::Name,
                                _ => crate::editor_commands::ComponentType::Custom(
                                    metadata.name.to_string()
                                ),
                            };
                            editor_state.command_queue_mut().enqueue(
                                crate::editor_commands::EditorCommand::RemoveComponent {
                                    entity,
                                    component_type,
                                }
                            );
                        }
                    } else {
                        ui.small("(required)").on_hover_text("This component cannot be removed");
                    }
                });
            } else if let Some(info) = component_info {
                // Fallback for components without metadata
                ui.label(format!("🔧 {}", info.name()));
                ui.small("(no metadata)");
            } else {
                ui.label("🔧 Unknown Component");
            }
        });
        ui.separator();
    }

    /// Draws Transform component editor with position, rotation, and scale controls.
    ///
    /// # How UI widgets connect to engine state
    /// Provides direct manipulation of Transform component values through
    /// drag values and sliders, with changes queued through command system.
    fn draw_transform_component(
        &self,
        ui: &mut egui::Ui,
        transform: &Transform,
        entity: Entity,
        editor_state: &mut EditorState,
    ) {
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
        if self.show_advanced {
            ui.horizontal(|ui| {
                if ui.button("Reset").clicked() {
                    new_transform = Transform::default();
                    changed = true;
                }
                if ui.button("Uniform Scale").clicked() {
                    let uniform = (new_transform.scale.x + new_transform.scale.y + new_transform.scale.z) / 3.0;
                    new_transform.scale = glam::Vec3::splat(uniform);
                    changed = true;
                }
            });
        }

        if changed {
            editor_state.command_queue_mut().enqueue(
                crate::editor_commands::EditorCommand::UpdateComponent {
                    entity,
                    update: crate::editor_commands::ComponentUpdate::Transform {
                        position: Some(new_transform.translation),
                        rotation: Some(new_transform.rotation),
                        scale: Some(new_transform.scale),
                    },
                }
            );
        }
    }

    /// Draws Name component editor with text field.
    ///
    /// # How UI widgets connect to engine state
    /// Provides editable text field for entity name with validation
    /// and command queue integration for safe updates.
    fn draw_name_component(
        &self,
        ui: &mut egui::Ui,
        name: &Name,
        entity: Entity,
        editor_state: &mut EditorState,
    ) {
        let mut name_text = name.as_str().to_string();
        
        ui.label("Name:");
        let response = ui.text_edit_singleline(&mut name_text);
        
        if response.changed() && !name_text.trim().is_empty() {
            editor_state.command_queue_mut().enqueue(
                crate::editor_commands::EditorCommand::UpdateComponent {
                    entity,
                    update: crate::editor_commands::ComponentUpdate::Name {
                        name: name_text.trim().to_string(),
                    },
                }
            );
        }
        
        ui.horizontal(|ui| {
            ui.small(format!("Length: {}", name.len()));
            if ui.small_button("📋").on_hover_text("Copy name").clicked() {
                ui.output_mut(|o| o.copied_text = name.as_str().to_string());
            }
        });
        
        if name_text.trim().is_empty() {
            ui.colored_label(egui::Color32::RED, "⚠️ Name cannot be empty");
        }
    }

    /// Draws generic component display based on metadata.
    ///
    /// # How UI widgets connect to engine state
    /// For components with metadata but no specific editor implementation,
    /// displays metadata information and basic component details.
    fn draw_generic_component(
        &self,
        ui: &mut egui::Ui,
        metadata: &engine_core::components::ComponentMetadata,
        component_info: Option<&bevy_ecs::component::ComponentInfo>,
        _entity: Entity,
    ) {
        ui.label("Generic component editor (not yet implemented)");
        
        if let Some(description) = metadata.description {
            ui.small(description);
        }
        
        if self.show_debug_info {
            if let Some(info) = component_info {
                ui.small(format!("Type: {}", info.name()));
                ui.small(format!("Storage: {:?}", info.storage_type()));
            }
        }
        
        ui.small("Specific editor not available - register a custom inspector for this component type");
    }

    /// Draws fallback display for components without metadata.
    ///
    /// # How UI widgets connect to engine state
    /// For completely unknown component types, displays basic type
    /// information from the ECS component registry.
    fn draw_unknown_component(
        &self,
        ui: &mut egui::Ui,
        component_info: Option<&bevy_ecs::component::ComponentInfo>,
        _entity: Entity,
    ) {
        ui.colored_label(egui::Color32::YELLOW, "⚠️ No metadata registered for this component");
        
        if let Some(info) = component_info {
            ui.small(format!("Type: {}", info.name()));
            if self.show_debug_info {
                ui.small(format!("Storage: {:?}", info.storage_type()));
            }
        }
        
        ui.small("Register component metadata in Core app to enable rich editing");
    }

    /// Draws component management section for adding new components.
    ///
    /// # How UI widgets connect to engine state
    /// Uses the Core app's metadata registry to populate a dropdown of
    /// available component types that can be added to the entity.
    fn draw_component_management(&self, ui: &mut egui::Ui, entity: Entity, app: &Core, editor_state: &mut EditorState) {
        ui.group(|ui| {
            ui.label("➕ Add Component");
            ui.separator();
            
            // Get all registered component types from metadata registry
            let categories = app.component_metadata().by_category();
            
            if categories.is_empty() {
                ui.small("No component types registered");
                return;
            }
            
            // // Use a stable ID for the ComboBox to prevent flickering
            // let combo_id = ui.make_persistent_id("add_component_combo");
            
            // egui::ComboBox::new(combo_id, "##add_component")
            //     .selected_text("Select component type...")
            //     .show_ui(ui, |ui| {
            //         // Sort categories by name for stable ordering
            //         let mut sorted_categories: Vec<_> = categories.iter().collect();
            //         sorted_categories.sort_by_key(|(category_name, _)| *category_name);
                    
            //         for (category, components) in sorted_categories {
            //             // Add category header without collapsing behavior
            //             ui.separator();
            //             ui.strong(format!("📁 {}", category));
            //             ui.separator();
                        
            //             // Sort components within category for stable ordering
            //             let mut sorted_components: Vec<_> = components.iter().collect();
            //             sorted_components.sort_by_key(|(_, metadata)| metadata.name);
                        
            //             for (_type_id, metadata) in sorted_components {
            //                 let icon = metadata.icon.unwrap_or("🔧");
            //                 let label = format!("  {} {}", icon, metadata.name);
                            
            //                 if ui.selectable_label(false, label).clicked() {
            //                     let component_type = match metadata.name {
            //                         "Transform" => crate::editor_commands::ComponentType::Transform,
            //                         "Name" => crate::editor_commands::ComponentType::Name,
            //                         _ => crate::editor_commands::ComponentType::Custom(metadata.name.to_string()),
            //                     };
                                
            //                     editor_state.command_queue_mut().enqueue(
            //                         crate::editor_commands::EditorCommand::AddComponent { entity, component_type }
            //                     );
            //                 }
                            
            //                 // Show component description on hover
            //                 if let Some(description) = metadata.description {
            //                     ui.label("").on_hover_text(description);
            //                 }
            //             }
            //         }
            //     });
            
            // ui.small("Components will be added with default values");
            
            // Add quick access buttons for common components
            ui.separator();
            ui.label("Quick Add:");
            ui.horizontal_wrapped(|ui| {
                if ui.small_button("📍 Transform").clicked() {
                    editor_state.command_queue_mut().enqueue(
                        crate::editor_commands::EditorCommand::AddComponent { 
                            entity, 
                            component_type: crate::editor_commands::ComponentType::Transform 
                        }
                    );
                }
                
                if ui.small_button("📝 Name").clicked() {
                    editor_state.command_queue_mut().enqueue(
                        crate::editor_commands::EditorCommand::AddComponent { 
                            entity, 
                            component_type: crate::editor_commands::ComponentType::Name 
                        }
                    );
                }
            });
        });
    }

    /// Draws editor camera controls for viewport navigation.
    ///
    /// # How UI widgets connect to engine state
    /// Provides direct manipulation of editor camera position stored in
    /// EditorState, independent of any game cameras in the ECS world.
    fn draw_editor_camera(&self, ui: &mut egui::Ui, editor_state: &mut EditorState) {
        ui.group(|ui| {
            ui.label("📷 Editor Camera");
            ui.separator();
            
            // Camera position editing
            let mut camera_pos = editor_state.camera_position();
            let mut camera_changed = false;
            
            ui.horizontal(|ui| {
                ui.label("Position:");
                camera_changed |= ui.add(egui::DragValue::new(&mut camera_pos.x).speed(0.1)).changed();
                camera_changed |= ui.add(egui::DragValue::new(&mut camera_pos.y).speed(0.1)).changed();
                camera_changed |= ui.add(egui::DragValue::new(&mut camera_pos.z).speed(0.1)).changed();
            });
            
            if camera_changed {
                editor_state.set_camera_position(camera_pos);
            }
            
            // Camera utility controls
            ui.horizontal(|ui| {
                if ui.button("Reset").clicked() {
                    editor_state.set_camera_position(glam::Vec3::new(0.0, 0.0, 10.0));
                }
                
                if ui.button("Focus Selected").clicked() {
                    if let Some(selected) = editor_state.selected_entity() {
                        println!("📷 Focus camera on entity {:?}", selected);
                        // TODO: Get entity Transform and focus camera on it
                    }
                }
            });
        });
    }
}

impl Default for InspectorPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl EditorPanel for InspectorPanel {
    fn name(&self) -> &str {
        &self.title
    }

    /// Draws the complete inspector interface with metadata-driven component rendering.
    ///
    /// # How UI widgets connect to engine state
    /// This method orchestrates the complete inspector workflow:
    ///
    /// ## Metadata-Driven Component Discovery
    /// ```rust
    /// // Get entity archetype from ECS world
    /// let archetype = entity_ref.archetype();
    /// for component_id in archetype.components() {
    ///     // Look up component type and metadata
    ///     if let Some(metadata) = app.component_metadata().get_by_id(type_id) {
    ///         // Render component using metadata information
    ///         self.draw_component_with_metadata(ui, metadata, entity, app, editor_state);
    ///     }
    /// }
    /// ```
    ///
    /// ## Plugin Extensibility
    /// ```rust
    /// // When plugins register new component types:
    /// app.register_component_metadata::<CustomComponent>(
    ///     ComponentMetadata::new("Custom Component").with_icon("⚙️")
    /// );
    /// // Inspector automatically discovers and displays them
    /// ```
    ///
    /// ## Real-Time Updates
    /// ```rust
    /// // Component changes are queued for safe application
    /// editor_state.command_queue_mut().enqueue(
    ///     EditorCommand::UpdateComponent { entity, update }
    /// );
    /// // Changes applied after UI frame completes
    /// ```
    fn draw(&mut self, ui: &mut egui::Ui, app: &mut Core, editor_state: &mut EditorState) {
        ui.heading("🔍 Inspector");
        ui.separator();

        // Inspector options
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.show_advanced, "Advanced");
            ui.checkbox(&mut self.show_debug_info, "Debug");
            
            if ui.button("🔄 Refresh").clicked() {
                self.invalidate_cache();
                println!("🔄 Inspector component cache invalidated");
            }
        });

        ui.separator();

        // Main inspector content
        if let Some(selected) = editor_state.selected_entity() {
            // Entity information section
            self.draw_entity_info(ui, selected, app, editor_state);
            ui.separator();
            
            // Component inspection section
            if app.world().get_entity(selected).is_ok() {
                self.draw_entity_components(ui, selected, app, editor_state);
                ui.separator();
                
                // Component management section
                self.draw_component_management(ui, selected, app, editor_state);
                ui.separator();
                
                // Entity actions
                ui.collapsing("Entity Actions", |ui| {
                    ui.horizontal(|ui| {
                        if ui.button("📋 Duplicate").clicked() {
                            editor_state.command_queue_mut().enqueue(
                                crate::editor_commands::EditorCommand::DuplicateEntity(selected)
                            );
                        }
                        
                        if ui.button("🗑 Delete").clicked() {
                            editor_state.command_queue_mut().enqueue(
                                crate::editor_commands::EditorCommand::DeleteEntity(selected)
                            );
                            editor_state.clear_selection();
                        }
                    });
                });
                
                ui.separator();
                
            } else {
                ui.colored_label(egui::Color32::RED, "⚠️ Selected entity no longer exists");
                if ui.button("Clear Selection").clicked() {
                    editor_state.clear_selection();
                }
            }
        } else {
            // No entity selected - show helpful information
            ui.vertical_centered(|ui| {
                ui.colored_label(egui::Color32::GRAY, "No entity selected");
                ui.small("Select an entity in the Scene Hierarchy to inspect its components");
                
                ui.separator();
                
                // Show available component types from metadata registry
                let component_count = app.component_metadata().all_metadata().count();
                ui.small(format!("Registered component types: {}", component_count));
                
                if self.show_debug_info && component_count > 0 {
                    ui.small("Available component types:");
                    for (_type_id, metadata) in app.component_metadata().all_metadata() {
                        let icon = metadata.icon.unwrap_or("🔧");
                        ui.small(format!("• {} {}", icon, metadata.name));
                    }
                }
            });
        }

        // Editor camera controls
        ui.separator();
        self.draw_editor_camera(ui, editor_state);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inspector_panel_creation() {
        let panel = InspectorPanel::new();
        assert_eq!(panel.name(), "Inspector");
        assert!(!panel.show_debug_info);
        assert!(!panel.show_advanced);
        assert!(!panel.cache_valid);
    }

    #[test]
    fn inspector_panel_custom_configuration() {
        let panel = InspectorPanel::with_title("Custom Inspector")
            .with_debug_info(true)
            .with_advanced_options(true);
            
        assert_eq!(panel.name(), "Custom Inspector");
        assert!(panel.show_debug_info);
        assert!(panel.show_advanced);
    }

    #[test]
    fn inspector_panel_cache_management() {
        let mut panel = InspectorPanel::new();
        assert!(!panel.cache_valid);
        
        panel.invalidate_cache();
        assert!(!panel.cache_valid);
    }

    #[test]
    fn inspector_panel_implements_traits() {
        let panel = InspectorPanel::new();
        
        // Test Debug trait
        let debug_str = format!("{:?}", panel);
        assert!(debug_str.contains("InspectorPanel"));
        
        // Test Clone trait
        let cloned = panel.clone();
        assert_eq!(panel, cloned);
        
        // Test PartialEq trait
        assert_eq!(panel, cloned);
    }

    #[test]
    fn inspector_panel_default() {
        let panel = InspectorPanel::default();
        assert_eq!(panel.name(), "Inspector");
    }
}
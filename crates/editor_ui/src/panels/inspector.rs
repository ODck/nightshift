//! Inspector panel for entity component editing in Nightshift editor.
//!
//! # How UI widgets connect to engine state
//! This panel demonstrates component editing patterns:
//! - Selected entity display from editor_state.selected_entity
//! - Component queries from ECS World for the selected entity
//! - Component value modifications through UI controls
//! - Editor camera controls independent of game cameras

use crate::EditorState;
use engine_core::app::Core;

/// Inspector panel for component editing and entity properties.
///
/// # How it connects to engine state
/// Provides detailed entity inspection and component editing:
/// - **Selected Entity Display**: Shows currently selected entity from editor state
/// - **Component Editing**: Modifies component values directly in ECS World
/// - **Entity Validation**: Verifies selected entity still exists before editing
/// - **Editor Camera Controls**: Independent camera manipulation for viewport
/// - **Component Discovery**: Queries and displays all components on selected entity
///
/// # Plugin extensibility
/// The inspector can be extended with custom component editors:
/// - Implement specialized UI for custom component types
/// - Add component-specific validation and constraints
/// - Support undo/redo operations for component modifications
/// - Integrate with asset assignment workflows
///
/// # Example: Custom component editor
/// ```rust
/// // Custom inspector for Transform components
/// if let Some(mut transform) = app.world_mut().get_mut::<Transform>(entity) {
///     ui.horizontal(|ui| {
///         ui.label("Position:");
///         ui.add(egui::DragValue::new(&mut transform.translation.x).prefix("X: "));
///         ui.add(egui::DragValue::new(&mut transform.translation.y).prefix("Y: "));
///         ui.add(egui::DragValue::new(&mut transform.translation.z).prefix("Z: "));
///     });
/// }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct InspectorPanel {
    /// Panel title displayed in the editor interface
    title: String,
    /// Whether to show advanced component options
    show_advanced: bool,
}

impl InspectorPanel {
    /// Creates a new inspector panel with default configuration.
    ///
    /// # Returns
    /// Panel configured for component editing with "Inspector" title
    pub fn new() -> Self {
        Self {
            title: "Inspector".to_string(),
            show_advanced: false,
        }
    }

    /// Creates an inspector panel with custom title.
    ///
    /// # Arguments
    /// * `title` - Custom title for the panel header
    ///
    /// # Returns
    /// Panel configured with the specified title
    pub fn with_title(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            show_advanced: false,
        }
    }

    /// Enables advanced component editing options.
    ///
    /// # Arguments
    /// * `show_advanced` - Whether to show advanced component controls
    ///
    /// # Returns
    /// Self for method chaining
    pub fn with_advanced_options(mut self, show_advanced: bool) -> Self {
        self.show_advanced = show_advanced;
        self
    }
}

impl Default for InspectorPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::gui::EditorPanel for InspectorPanel {
    fn name(&self) -> &str {
        &self.title
    }

    /// Draws component editing interface with direct engine state access.
    ///
    /// # How UI widgets connect to engine state
    /// This method demonstrates comprehensive component editing workflow:
    ///
    /// ## Selected Entity Inspection
    /// ```rust
    /// // Get selected entity from editor state
    /// if let Some(selected) = editor_state.selected_entity() {
    ///     // Verify entity exists in ECS World
    ///     if let Some(entity_ref) = app.world().get_entity(selected) {
    ///         // Query and display components
    ///         for component_id in entity_ref.archetype().components() {
    ///             // Display component editor UI
    ///         }
    ///     }
    /// }
    /// ```
    ///
    /// ## Component Value Editing
    /// ```rust
    /// // Direct component modification through ECS World
    /// if let Some(mut transform) = app.world_mut().get_mut::<Transform>(entity) {
    ///     // UI controls directly modify component values
    ///     ui.add(egui::Slider::new(&mut transform.translation.x, -10.0..=10.0));
    ///     // Changes are immediately reflected in the engine
    /// }
    /// ```
    ///
    /// ## Editor Camera Integration
    /// ```rust
    /// // Editor camera controls independent of game cameras
    /// let mut camera_pos = editor_state.camera_position();
    /// if ui.add(egui::Slider::new(&mut camera_pos.x, -10.0..=10.0)).changed() {
    ///     editor_state.set_camera_position(camera_pos);
    /// }
    /// ```
    ///
    /// # Arguments
    /// * `ui` - egui UI context for widget rendering and input handling
    /// * `app` - Mutable Core app reference for ECS World component access
    /// * `editor_state` - Mutable editor state for selection and editor camera
    fn draw(&mut self, ui: &mut egui::Ui, app: &mut Core, editor_state: &mut EditorState) {
        ui.heading("🔍 Inspector");
        ui.separator();

        // Inspector options
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.show_advanced, "Advanced");
            
            if ui.button("🔄 Refresh").clicked() {
                println!("🔄 Inspector refresh requested");
            }
        });

        ui.separator();

        // Selected entity inspection and component editing
        if let Some(selected) = editor_state.selected_entity() {
            ui.label(format!("Inspecting Entity: {:?}", selected));
            
            // Verify entity still exists in the ECS World
            if app.world().get_entity(selected).is_ok() {
                ui.colored_label(egui::Color32::GREEN, "✅ Entity exists in world");
                
                ui.separator();
                
                // Component editing section
                ui.collapsing("Components", |ui| {
                    ui.label("Component Count: (To be implemented)");
                    ui.small("Component editing will be implemented when component system is ready");
                    
                    // TODO: Implement component discovery and editing
                    // Example pattern for future implementation:
                    //
                    // for component_id in entity_ref.archetype().components() {
                    //     ui.collapsing(component_name, |ui| {
                    //         // Component-specific editor UI
                    //         match component_id {
                    //             TRANSFORM_COMPONENT => self.draw_transform_editor(ui, app, selected),
                    //             MESH_COMPONENT => self.draw_mesh_editor(ui, app, selected),
                    //             // ... other component types
                    //         }
                    //     });
                    // }
                    
                    if self.show_advanced {
                        ui.separator();
                        ui.label("Advanced Options:");
                        ui.small("- Raw component data view");
                        ui.small("- Component addition/removal");
                        ui.small("- Entity archetype information");
                    }
                });
                
                ui.separator();
                
                // Entity management actions
                ui.collapsing("Entity Actions", |ui| {
                    ui.horizontal(|ui| {
                        if ui.button("📋 Duplicate Entity").clicked() {
                            editor_state.command_queue_mut().enqueue(
                                crate::editor_commands::EditorCommand::DuplicateEntity(selected)
                            );
                            println!("📋 Enqueued entity duplication from inspector");
                        }
                        
                        if ui.button("🗑 Delete Entity").clicked() {
                            editor_state.command_queue_mut().enqueue(
                                crate::editor_commands::EditorCommand::DeleteEntity(selected)
                            );
                            editor_state.clear_selection();
                            println!("🗑️ Enqueued entity deletion from inspector");
                        }
                    });
                    
                    if ui.button("📝 Rename Entity").clicked() {
                        // TODO: Implement entity renaming dialog
                        println!("📝 Entity rename requested");
                    }
                });
                
                ui.separator();
                
            } else {
                ui.colored_label(egui::Color32::RED, "⚠️ Selected entity no longer exists");
                
                if ui.button("Clear Selection").clicked() {
                    editor_state.clear_selection();
                    println!("🧹 Cleared invalid entity selection");
                }
            }
        } else {
            ui.colored_label(egui::Color32::GRAY, "No entity selected");
            ui.small("Select an entity in the Scene Hierarchy to inspect its components");
        }

        ui.separator();

        // Editor camera controls (independent of game cameras)
        ui.collapsing("Editor Camera", |ui| {
            ui.label("Camera Position:");
            
            let mut camera_pos = editor_state.camera_position();
            let mut changed = false;
            
            ui.horizontal(|ui| {
                changed |= ui.add(
                    egui::DragValue::new(&mut camera_pos.x)
                        .prefix("X: ")
                        .speed(0.1)
                ).changed();
                
                changed |= ui.add(
                    egui::DragValue::new(&mut camera_pos.y)
                        .prefix("Y: ")
                        .speed(0.1)
                ).changed();
                
                changed |= ui.add(
                    egui::DragValue::new(&mut camera_pos.z)
                        .prefix("Z: ")
                        .speed(0.1)
                ).changed();
            });
            
            // Alternative slider controls for camera
            if self.show_advanced {
                ui.label("Slider Controls:");
                changed |= ui.add(egui::Slider::new(&mut camera_pos.x, -10.0..=10.0).text("X")).changed();
                changed |= ui.add(egui::Slider::new(&mut camera_pos.y, -10.0..=10.0).text("Y")).changed();
                changed |= ui.add(egui::Slider::new(&mut camera_pos.z, -10.0..=10.0).text("Z")).changed();
            }
            
            if changed {
                editor_state.set_camera_position(camera_pos);
                println!("📹 Editor camera position updated: {:?}", camera_pos);
            }
            
            ui.horizontal(|ui| {
                if ui.button("🎯 Reset").clicked() {
                    editor_state.set_camera_position(glam::Vec3::new(0.0, 0.0, 5.0));
                    println!("🎯 Editor camera reset to default position");
                }
                
                if ui.button("🏠 Focus Origin").clicked() {
                    editor_state.set_camera_position(glam::Vec3::new(0.0, 0.0, 5.0));
                    println!("🏠 Editor camera focused on world origin");
                }
            });
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::EditorPanel;

    #[test]
    fn inspector_panel_creation() {
        let panel = InspectorPanel::new();
        assert_eq!(panel.name(), "Inspector");
        assert!(!panel.show_advanced);
    }

    #[test]
    fn inspector_panel_custom_title() {
        let panel = InspectorPanel::with_title("Custom Inspector");
        assert_eq!(panel.name(), "Custom Inspector");
    }

    #[test]
    fn inspector_panel_with_advanced() {
        let panel = InspectorPanel::new().with_advanced_options(true);
        assert!(panel.show_advanced);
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
    }
}
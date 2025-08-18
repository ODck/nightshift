//! Scene hierarchy panel for entity management in Nightshift editor.
//!
//! # How UI widgets connect to engine state
//! This panel demonstrates entity management patterns through the command queue system:
//! - Entity creation through "Create Entity" button → CreateEntity command
//! - Entity selection through clickable list → Updates editor_state.selected_entity
//! - Entity deletion through delete buttons → DeleteEntity command
//! - Real-time entity display through ECS World queries

use crate::{EditorState, editor_commands::EditorCommand};
use bevy_ecs::entity::Entity;
use engine_core::app::Core;

/// Scene hierarchy panel for entity management and selection.
///
/// # How it connects to engine state
/// Provides comprehensive entity management interface:
/// - **Entity Creation**: "Create Entity" button enqueues CreateEntity commands
/// - **Entity Display**: Queries ECS World for all entities and displays them
/// - **Entity Selection**: Click handling updates editor_state.selected_entity
/// - **Entity Deletion**: Delete buttons enqueue DeleteEntity commands
/// - **Visual Feedback**: Selected entities are highlighted in the list
///
/// # Plugin extensibility
/// This panel serves as a template for custom entity management panels:
/// - Extend with entity filtering and searching capabilities
/// - Add context menus for additional entity operations
/// - Implement drag-drop for entity hierarchy organization
/// - Support entity grouping and parenting systems
///
/// # Example: Integration with custom entity types
/// ```rust
/// // Custom panel for level design entities
/// impl EditorPanel for LevelDesignPanel {
///     fn draw(&mut self, ui: &mut egui::Ui, app: &mut Core, editor_state: &mut EditorState) {
///         // Filter entities by level design components
///         let level_entities = app.world().query::<(Entity, &LevelMarker)>();
///         for (entity, _) in level_entities.iter(app.world()) {
///             // Custom entity display logic
///         }
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct SceneHierarchyPanel {
    /// Panel title displayed in the editor interface
    title: String,
    /// Whether entity details should be shown in expanded form
    show_details: bool,
}

impl SceneHierarchyPanel {
    /// Creates a new scene hierarchy panel with default configuration.
    ///
    /// # Returns
    /// Panel configured for standard entity management with "Scene Hierarchy" title
    pub fn new() -> Self {
        Self {
            title: "Scene Hierarchy".to_string(),
            show_details: false,
        }
    }

    /// Creates a scene hierarchy panel with custom title.
    ///
    /// # Arguments
    /// * `title` - Custom title for the panel header
    ///
    /// # Returns
    /// Panel configured with the specified title and default settings
    pub fn with_title(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            show_details: false,
        }
    }

    /// Toggles detailed entity information display.
    ///
    /// # Arguments
    /// * `show_details` - Whether to show extended entity information
    ///
    /// # Returns
    /// Self for method chaining
    pub fn with_details(mut self, show_details: bool) -> Self {
        self.show_details = show_details;
        self
    }
}

impl Default for SceneHierarchyPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::gui::EditorPanel for SceneHierarchyPanel {
    fn name(&self) -> &str {
        &self.title
    }

    /// Draws entity management interface with direct engine state access.
    ///
    /// # How UI widgets connect to engine state
    /// This method demonstrates the complete entity management workflow:
    ///
    /// ## Entity Query and Display
    /// ```rust
    /// // Query all entities from ECS World
    /// let mut query = app.world().query::<Entity>();
    /// let entities: Vec<Entity> = query.iter(app.world()).collect();
    /// 
    /// // Display with selection state
    /// for entity in entities {
    ///     let is_selected = editor_state.selected_entity() == Some(entity);
    ///     if ui.selectable_label(is_selected, format!("Entity {:?}", entity)).clicked() {
    ///         editor_state.select_entity(entity);
    ///     }
    /// }
    /// ```
    ///
    /// ## Command Queue Integration
    /// ```rust
    /// // Entity creation through command queue
    /// if ui.button("Create Entity").clicked() {
    ///     editor_state.command_queue_mut().enqueue(
    ///         EditorCommand::CreateEntity("New Entity".to_string())
    ///     );
    /// }
    /// 
    /// // Entity deletion through command queue
    /// if ui.button("Delete").clicked() {
    ///     editor_state.command_queue_mut().enqueue(
    ///         EditorCommand::DeleteEntity(selected_entity)
    ///     );
    /// }
    /// ```
    ///
    /// # Arguments
    /// * `ui` - egui UI context for widget rendering and input handling
    /// * `app` - Mutable Core app reference for ECS World access
    /// * `editor_state` - Mutable editor state for selection and command management
    fn draw(&mut self, ui: &mut egui::Ui, app: &mut Core, editor_state: &mut EditorState) {
        ui.heading("🌳 Scene Hierarchy");
        ui.separator();

        // Entity creation controls with command queue integration
        ui.horizontal(|ui| {
            if ui.button("➕ Create Entity").clicked() {
                editor_state.command_queue_mut().enqueue(
                    EditorCommand::CreateEntity("New Entity".to_string())
                );
                println!("📝 Enqueued entity creation command");
            }
            
            if ui.button("🔄 Refresh").clicked() {
                println!("🔄 Scene hierarchy refresh requested");
            }

            // Toggle detailed view
            ui.checkbox(&mut self.show_details, "Show Details");
        });
        
        ui.separator();

        // Query entities from ECS World - demonstrates direct engine state access
        let entities: Vec<Entity> = {
            let mut query = app.world_mut().query::<Entity>();
            query.iter(app.world()).collect()
        };

        ui.label(format!("Entities ({}): ", entities.len()));
        
        // Scrollable entity list with selection and management controls
        egui::ScrollArea::vertical()
            .max_height(300.0)
            .show(ui, |ui| {
                for (index, entity) in entities.iter().enumerate() {
                    let is_selected = editor_state.selected_entity() == Some(*entity);
                    
                    ui.horizontal(|ui| {
                        // Entity selection button with visual feedback
                        let entity_name = if self.show_details {
                            format!("Entity {} (ID: {:?})", index + 1, entity)
                        } else {
                            format!("Entity {}", index + 1)
                        };
                        
                        if ui.selectable_label(is_selected, &entity_name).clicked() {
                            editor_state.select_entity(*entity);
                            println!("🎯 Selected entity: {:?}", entity);
                        }
                        
                        // Entity management buttons
                        if ui.small_button("📋").on_hover_text("Duplicate entity").clicked() {
                            editor_state.command_queue_mut().enqueue(
                                EditorCommand::DuplicateEntity(*entity)
                            );
                            println!("📋 Enqueued entity duplication command");
                        }
                        
                        if ui.small_button("🗑").on_hover_text("Delete entity").clicked() {
                            editor_state.command_queue_mut().enqueue(
                                EditorCommand::DeleteEntity(*entity)
                            );
                            
                            // Clear selection if deleting the selected entity
                            if editor_state.selected_entity() == Some(*entity) {
                                editor_state.clear_selection();
                            }
                            println!("🗑️ Enqueued entity deletion command for: {:?}", entity);
                        }
                    });

                    // Show additional entity details if enabled
                    if self.show_details {
                        ui.indent("entity_details", |ui| {
                            ui.small(format!("Components: (To be implemented)"));
                            // TODO: Query and display components when component system is ready
                        });
                    }
                }
            });

        // Empty state handling
        if entities.is_empty() {
            ui.separator();
            ui.vertical_centered(|ui| {
                ui.colored_label(
                    egui::Color32::GRAY,
                    "No entities in scene"
                );
                ui.small("Click 'Create Entity' to add one");
            });
        }
        
        ui.separator();
        
        // Selection info and quick actions
        if let Some(selected) = editor_state.selected_entity() {
            ui.group(|ui| {
                ui.label(format!("Selected: {:?}", selected));
                
                // Verify entity still exists in the world
                if app.world().get_entity(selected).is_ok() {
                    ui.colored_label(egui::Color32::GREEN, "✅ Valid entity");
                    
                    ui.horizontal(|ui| {
                        if ui.button("📋 Duplicate").clicked() {
                            editor_state.command_queue_mut().enqueue(
                                EditorCommand::DuplicateEntity(selected)
                            );
                            println!("📋 Enqueued entity duplication command");
                        }
                        
                        if ui.button("❌ Delete").clicked() {
                            editor_state.command_queue_mut().enqueue(
                                EditorCommand::DeleteEntity(selected)
                            );
                            editor_state.clear_selection();
                            println!("❌ Enqueued selected entity deletion");
                        }
                    });
                } else {
                    ui.colored_label(egui::Color32::RED, "⚠️ Entity no longer exists");
                    if ui.button("Clear Selection").clicked() {
                        editor_state.clear_selection();
                    }
                }
            });
        } else {
            ui.colored_label(egui::Color32::GRAY, "No entity selected");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::EditorPanel;

    #[test]
    fn scene_hierarchy_panel_creation() {
        let panel = SceneHierarchyPanel::new();
        assert_eq!(panel.name(), "Scene Hierarchy");
        assert!(!panel.show_details);
    }

    #[test]
    fn scene_hierarchy_panel_custom_title() {
        let panel = SceneHierarchyPanel::with_title("Custom Scene");
        assert_eq!(panel.name(), "Custom Scene");
    }

    #[test]
    fn scene_hierarchy_panel_with_details() {
        let panel = SceneHierarchyPanel::new().with_details(true);
        assert!(panel.show_details);
    }

    #[test]
    fn scene_hierarchy_panel_implements_traits() {
        let panel = SceneHierarchyPanel::new();
        
        // Test Debug trait
        let debug_str = format!("{:?}", panel);
        assert!(debug_str.contains("SceneHierarchyPanel"));
        
        // Test Clone trait
        let cloned = panel.clone();
        assert_eq!(panel, cloned);
    }
}
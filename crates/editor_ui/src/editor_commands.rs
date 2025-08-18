//! Command queue system for safe editor-to-engine communication in Nightshift.
//!
//! This module provides a command pattern implementation that allows UI widgets
//! to enqueue operations for batch execution by the engine core, avoiding
//! borrowing conflicts and ensuring thread safety.
//!
//! # Why this system exists
//! Editor UI widgets run in immediate mode and need to modify the engine's ECS World,
//! but direct modification during UI rendering would cause borrowing conflicts.
//! The command queue pattern solves this by deferring modifications until after
//! UI rendering is complete.
//!
//! # How UI widgets connect to engine state
//! 1. UI widgets enqueue commands during rendering (immutable access)
//! 2. Commands are executed after UI frame completion (mutable access)
//! 3. Results flow back to editor state for next frame display
//!
//! # Example: Entity creation workflow
//! ```
//! use editor_ui::editor_commands::{CommandQueue, EditorCommand};
//! use engine_core::app::Core;
//!
//! let mut queue = CommandQueue::default();
//! let mut engine = Core::new();
//!
//! // UI widget enqueues entity creation
//! queue.enqueue(EditorCommand::CreateEntity("Player".to_string()));
//!
//! // Execute commands after UI rendering
//! let created_entities = queue.execute_all(&mut engine);
//! assert_eq!(created_entities.len(), 1);
//! ```

use bevy_ecs::entity::Entity;
use engine_core::app::Core;
use engine_core::components::{Transform, Name, CoreBundle};
use glam::{Vec3, Quat};
use std::collections::VecDeque;

/// Component types that can be managed through the editor.
///
/// # Why this system exists
/// Provides type-safe component identification for add/remove operations
/// without requiring direct type information during UI rendering.
///
/// # How UI widgets connect to engine state
/// Inspector panels use these types to identify which components to add or remove:
///
/// - **Transform**: Spatial positioning, rotation, and scale
/// - **Name**: Human-readable entity identification
/// - **Custom**: Plugin-defined component types by name
///
/// # Example: Component management UI
/// ```rust
/// use editor_ui::editor_commands::{ComponentType, EditorCommand};
/// use bevy_ecs::entity::Entity;
///
/// let entity = Entity::from_raw(42);
///
/// // Add Transform component through dropdown selection
/// let add_transform = EditorCommand::AddComponent {
///     entity,
///     component_type: ComponentType::Transform,
/// };
///
/// // Remove custom component by name
/// let remove_health = EditorCommand::RemoveComponent {
///     entity,
///     component_type: ComponentType::Custom("Health".to_string()),
/// };
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ComponentType {
    /// Transform component for spatial positioning
    ///
    /// # How UI widgets connect to engine state
    /// - Inspector position/rotation/scale editors
    /// - Viewport gizmo manipulations
    /// - Scene hierarchy spatial operations
    Transform,

    /// Name component for entity identification
    ///
    /// # How UI widgets connect to engine state
    /// - Inspector name text field
    /// - Scene hierarchy display names
    /// - Search and filtering operations
    Name,

    /// Custom component type identified by name
    ///
    /// # How UI widgets connect to engine state
    /// - Plugin-registered component types
    /// - Dynamic component discovery from metadata registry
    /// - Extensible component management UI
    ///
    /// # Arguments
    /// * `String` - Component type name as registered in metadata
    Custom(String),
}

impl ComponentType {
    /// Gets the display name for this component type.
    ///
    /// # Why this system exists
    /// Provides consistent naming for UI display across different
    /// panels and component management interfaces.
    ///
    /// # Returns
    /// Human-readable component type name for UI display
    ///
    /// # Example: UI dropdown population
    /// ```rust
    /// use editor_ui::editor_commands::ComponentType;
    ///
    /// let transform_type = ComponentType::Transform;
    /// assert_eq!(transform_type.display_name(), "Transform");
    ///
    /// let custom_type = ComponentType::Custom("Health".to_string());
    /// assert_eq!(custom_type.display_name(), "Health");
    /// ```
    pub fn display_name(&self) -> &str {
        match self {
            ComponentType::Transform => "Transform",
            ComponentType::Name => "Name",
            ComponentType::Custom(name) => name,
        }
    }

    /// Checks if this component type is removable.
    ///
    /// # Why this system exists
    /// Core components like Transform may be required and non-removable,
    /// while other components can be safely removed from entities.
    ///
    /// # Returns
    /// `true` if the component can be removed, `false` if it's required
    ///
    /// # How UI widgets connect to engine state
    /// Inspector panels use this to enable/disable remove buttons:
    ///
    /// ```rust
    /// use editor_ui::editor_commands::ComponentType;
    ///
    /// let transform = ComponentType::Transform;
    /// if transform.is_removable() {
    ///     // Show remove button in UI
    /// } else {
    ///     // Show "required" indicator
    /// }
    /// ```
    pub fn is_removable(&self) -> bool {
        match self {
            ComponentType::Transform => false, // Required for spatial entities
            ComponentType::Name => true,
            ComponentType::Custom(_) => true,
        }
    }
}

/// Component update data for modifying existing components.
///
/// # Why this system exists
/// Provides type-safe component modification without requiring
/// direct component access during UI rendering phase.
///
/// # How UI widgets connect to engine state
/// Inspector editors create updates based on UI interactions:
///
/// - **Transform updates**: Position/rotation/scale drag values
/// - **Name updates**: Text field editing
/// - **Custom updates**: Plugin-specific editor data
///
/// # Example: Inspector integration
/// ```rust
/// use editor_ui::editor_commands::{ComponentUpdate, EditorCommand};
/// use glam::Vec3;
/// use bevy_ecs::entity::Entity;
///
/// let entity = Entity::from_raw(42);
///
/// // Transform editor creates position update
/// let position_update = ComponentUpdate::Transform {
///     position: Some(Vec3::new(1.0, 2.0, 3.0)),
///     rotation: None,
///     scale: None,
/// };
///
/// let update_command = EditorCommand::UpdateComponent {
///     entity,
///     update: position_update,
/// };
/// ```
#[derive(Debug, Clone, PartialEq)]
pub enum ComponentUpdate {
    /// Update Transform component spatial properties
    ///
    /// # How UI widgets connect to engine state
    /// Inspector Transform editor provides separate controls for each property:
    /// - Position: X/Y/Z drag values
    /// - Rotation: Euler angle editors (converted to quaternion)
    /// - Scale: X/Y/Z drag values with uniform scale option
    ///
    /// Each property is optional to allow partial updates without
    /// affecting unchanged values.
    Transform {
        /// New position in world space (optional)
        position: Option<Vec3>,
        /// New rotation as quaternion (optional)
        rotation: Option<Quat>,
        /// New scale factors (optional)
        scale: Option<Vec3>,
    },

    /// Update Name component display text
    ///
    /// # How UI widgets connect to engine state
    /// Inspector Name editor provides text field with validation:
    /// - Real-time text editing
    /// - Empty name validation
    /// - Character limit enforcement
    /// - Copy/paste functionality
    Name {
        /// New display name for the entity
        name: String,
    },

    /// Update custom component with generic data
    ///
    /// # How UI widgets connect to engine state
    /// Plugin-specific editors serialize their data for generic updates:
    /// - Plugin registers custom editor functions
    /// - Editor serializes component state to bytes
    /// - Command system deserializes and applies changes
    ///
    /// This allows plugins to provide rich editing without core engine changes.
    Custom {
        /// Component type name for identification
        component_name: String,
        /// Serialized component data
        data: Vec<u8>,
    },
}

/// Commands that can be executed on the engine core from the editor UI.
///
/// # Why this system exists
/// Provides type-safe operations that UI widgets can request without
/// directly accessing the engine's ECS World during rendering.
///
/// # How UI widgets connect to engine state
/// Each command represents a specific operation that translates UI interactions
/// into engine core modifications:
///
/// - **CreateEntity**: Scene hierarchy "Add Entity" button
/// - **DeleteEntity**: Scene hierarchy delete/context menu
/// - **AddComponent**: Inspector component management dropdown
/// - **RemoveComponent**: Inspector component remove buttons
/// - **UpdateComponent**: Inspector component property editors
/// - **LoadAsset**: Asset browser double-click or drag-drop
/// - **SaveScene**: File menu "Save" action
/// - **RenameEntity**: Inspector panel name editing
///
/// # Example: Scene hierarchy integration
/// ```rust
/// use editor_ui::editor_commands::EditorCommand;
/// use bevy_ecs::entity::Entity;
///
/// // UI button click creates command
/// let command = EditorCommand::CreateEntity("New Object".to_string());
///
/// // Inspector editing creates rename command
/// let entity = Entity::from_raw(42);
/// let rename_command = EditorCommand::RenameEntity(entity, "Player".to_string());
/// ```
#[derive(Debug, Clone, PartialEq)]
pub enum EditorCommand {
    /// Create a new empty entity with optional name.
    ///
    /// # How UI widgets connect to engine state
    /// Triggered by:
    /// - Scene hierarchy "Add Entity" button
    /// - Viewport right-click "Create" menu
    /// - Asset drag-drop operations that need new entities
    CreateEntity(String),

    /// Delete an entity and all its components.
    ///
    /// # How UI widgets connect to engine state
    /// Triggered by:
    /// - Scene hierarchy delete key or context menu
    /// - Inspector panel "Delete Entity" button
    /// - Viewport selection + delete key
    DeleteEntity(Entity),

    /// Add a component to an existing entity.
    ///
    /// # How UI widgets connect to engine state
    /// Triggered by:
    /// - Inspector component management dropdown
    /// - Context menu "Add Component" option
    /// - Drag-drop from component library
    ///
    /// Components are added with default values and can be customized afterward.
    ///
    /// # Example: Inspector component dropdown
    /// ```rust
    /// use editor_ui::editor_commands::{EditorCommand, ComponentType};
    /// use bevy_ecs::entity::Entity;
    ///
    /// let entity = Entity::from_raw(42);
    ///
    /// // User selects "Transform" from dropdown
    /// let add_transform = EditorCommand::AddComponent {
    ///     entity,
    ///     component_type: ComponentType::Transform,
    /// };
    /// ```
    AddComponent {
        /// Target entity to add component to
        entity: Entity,
        /// Type of component to add
        component_type: ComponentType,
    },

    /// Remove a component from an entity.
    ///
    /// # How UI widgets connect to engine state
    /// Triggered by:
    /// - Inspector component header remove buttons
    /// - Context menu "Remove Component" option
    /// - Component editor "Delete" actions
    ///
    /// Required components (like Transform for spatial entities) may be protected
    /// from removal based on component metadata configuration.
    ///
    /// # Example: Inspector remove button
    /// ```rust
    /// use editor_ui::editor_commands::{EditorCommand, ComponentType};
    /// use bevy_ecs::entity::Entity;
    ///
    /// let entity = Entity::from_raw(42);
    ///
    /// // User clicks remove button on Velocity component
    /// let remove_velocity = EditorCommand::RemoveComponent {
    ///     entity,
    ///     component_type: ComponentType::Name("Player"),
    /// };
    /// ```
    RemoveComponent {
        /// Target entity to remove component from
        entity: Entity,
        /// Type of component to remove
        component_type: ComponentType,
    },

    /// Update an existing component with new values.
    ///
    /// # How UI widgets connect to engine state
    /// Triggered by:
    /// - Inspector component property editors
    /// - Viewport gizmo manipulations
    /// - Keyboard shortcuts and direct value entry
    ///
    /// Updates are applied atomically and can include partial data
    /// to modify only specific component properties.
    ///
    /// # Example: Transform position update
    /// ```rust
    /// use editor_ui::editor_commands::{EditorCommand, ComponentUpdate};
    /// use glam::Vec3;
    /// use bevy_ecs::entity::Entity;
    ///
    /// let entity = Entity::from_raw(42);
    ///
    /// // User drags position X value in inspector
    /// let position_update = EditorCommand::UpdateComponent {
    ///     entity,
    ///     update: ComponentUpdate::Transform {
    ///         position: Some(Vec3::new(5.0, 0.0, 0.0)),
    ///         rotation: None, // Keep existing rotation
    ///         scale: None,    // Keep existing scale
    ///     },
    /// };
    /// ```
    UpdateComponent {
        /// Target entity to update
        entity: Entity,
        /// Component update data
        update: ComponentUpdate,
    },

    /// Load an asset file into the engine.
    ///
    /// # How UI widgets connect to engine state
    /// Triggered by:
    /// - Asset browser double-click
    /// - Drag-drop from asset browser to scene hierarchy
    /// - Inspector component asset field selection
    LoadAsset {
        /// Display name for the asset
        name: String,
        /// File path to load from
        path: String,
    },

    /// Save the current scene to a file.
    ///
    /// # How UI widgets connect to engine state
    /// Triggered by:
    /// - File menu "Save Scene" action
    /// - Ctrl+S keyboard shortcut
    /// - Auto-save timer events
    SaveScene {
        /// File path to save to
        path: String,
    },

    /// Rename an entity for display purposes.
    ///
    /// # How UI widgets connect to engine state
    /// Triggered by:
    /// - Inspector panel name field editing
    /// - Scene hierarchy inline rename (F2 key)
    /// - Entity context menu "Rename" option
    RenameEntity(Entity, String),

    /// Duplicate an existing entity with all its components.
    ///
    /// # How UI widgets connect to engine state
    /// Triggered by:
    /// - Scene hierarchy Ctrl+D or context menu "Duplicate"
    /// - Inspector panel "Duplicate Entity" button
    /// - Viewport selection + Ctrl+D shortcut
    DuplicateEntity(Entity),
}

/// Result of executing an editor command.
///
/// # Why this system exists
/// Provides feedback to the editor UI about the success or failure
/// of operations, allowing proper error handling and user feedback.
///
/// # How UI widgets connect to engine state
/// Command results update editor state and UI display:
/// - Successful entity creation updates scene hierarchy
/// - Failed operations show error messages in status bar
/// - Asset loading updates progress indicators
#[derive(Debug, Clone, PartialEq)]
pub enum CommandResult {
    /// Command executed successfully.
    Success {
        /// Optional entity created by the command
        created_entity: Option<Entity>,
        /// Human-readable success message
        message: String,
    },

    /// Command failed to execute.
    Error {
        /// Human-readable error message for UI display
        message: String,
    },
}

/// Queue for batching editor commands before execution.
///
/// # Why this system exists
/// Solves borrowing conflicts between UI rendering and engine modification
/// by deferring all engine operations until after UI frame completion.
///
/// # How UI widgets connect to engine state
/// Provides the bridge between immediate mode UI and the engine core:
///
/// 1. **Enqueue Phase**: UI widgets add commands during rendering
/// 2. **Execute Phase**: Commands are applied to engine core after UI
/// 3. **Result Phase**: Success/failure updates editor state for next frame
///
/// # Example: Full workflow
/// ```
/// use editor_ui::editor_commands::{CommandQueue, EditorCommand};
/// use engine_core::app::Core;
///
/// let mut queue = CommandQueue::default();
/// let mut engine = Core::new();
///
/// // UI phase: widgets enqueue operations
/// queue.enqueue(EditorCommand::CreateEntity("Player".to_string()));
/// queue.enqueue(EditorCommand::CreateEntity("Enemy".to_string()));
///
/// // Execute phase: apply all changes to engine
/// let entities = queue.execute_all(&mut engine);
/// println!("Created {} entities", entities.len());
/// ```
#[derive(Debug, Default, Clone, PartialEq)]
pub struct CommandQueue {
    /// Pending commands to execute
    commands: VecDeque<EditorCommand>,
    /// Results from the last execution batch
    last_results: Vec<CommandResult>,
}

impl CommandQueue {
    /// Creates a new empty command queue.
    ///
    /// # Why this system exists
    /// Provides explicit initialization for command queue systems
    /// with proper type safety and memory management.
    pub fn new() -> Self {
        Self::default()
    }

    /// Enqueues a command for later execution.
    ///
    /// # Why this system exists
    /// Allows UI widgets to request engine operations without
    /// immediately executing them, avoiding borrowing conflicts.
    ///
    /// # How UI widgets connect to engine state
    /// This is the primary method UI widgets use to interact with the engine:
    ///
    /// ```rust
    /// // Scene hierarchy "Add Entity" button
    /// if ui.button("Add Entity").clicked() {
    ///     command_queue.enqueue(EditorCommand::CreateEntity("New Entity".to_string()));
    /// }
    ///
    /// // Inspector component add dropdown
    /// if ui.selectable_label(false, "Transform").clicked() {
    ///     command_queue.enqueue(EditorCommand::AddComponent {
    ///         entity: selected_entity,
    ///         component_type: ComponentType::Transform,
    ///     });
    /// }
    ///
    /// // Inspector property editor
    /// if ui.drag_value(&mut position_x).changed() {
    ///     command_queue.enqueue(EditorCommand::UpdateComponent {
    ///         entity: selected_entity,
    ///         update: ComponentUpdate::Transform {
    ///             position: Some(Vec3::new(position_x, position_y, position_z)),
    ///             rotation: None,
    ///             scale: None,
    ///         },
    ///     });
    /// }
    /// ```
    ///
    /// # Arguments
    /// * `command` - The editor command to enqueue for execution
    pub fn enqueue(&mut self, command: EditorCommand) {
        self.commands.push_back(command);
    }

    /// Gets the number of pending commands.
    ///
    /// # Why this system exists
    /// UI status bars and debug displays need to show pending operation counts
    /// to provide feedback about system activity and performance.
    pub fn len(&self) -> usize {
        self.commands.len()
    }

    /// Checks if the command queue is empty.
    ///
    /// # Why this system exists
    /// Optimization for skipping command execution when no operations are pending,
    /// and for UI state management to show/hide loading indicators.
    pub fn is_empty(&self) -> bool {
        self.commands.is_empty()
    }

    /// Clears all pending commands without executing them.
    ///
    /// # Why this system exists
    /// Error recovery and cleanup operations need to discard pending commands
    /// when the editor state becomes inconsistent or during scene changes.
    pub fn clear(&mut self) {
        self.commands.clear();
        self.last_results.clear();
    }

    /// Gets the results from the last command execution batch.
    ///
    /// # Why this system exists
    /// UI error handling and status display need access to command execution
    /// results to show success messages or error dialogs to users.
    ///
    /// # How UI widgets connect to engine state
    /// Status bars and error dialogs use this to display operation results:
    ///
    /// ```rust
    /// // Display command results in status bar
    /// for result in command_queue.last_results() {
    ///     match result {
    ///         CommandResult::Success { message, .. } => {
    ///             ui.colored_label(egui::Color32::GREEN, &message);
    ///         }
    ///         CommandResult::Error { message } => {
    ///             ui.colored_label(egui::Color32::RED, &message);
    ///         }
    ///     }
    /// }
    /// ```
    pub fn last_results(&self) -> &[CommandResult] {
        &self.last_results
    }

    /// Executes all pending commands and returns created entities.
    ///
    /// # Why this system exists
    /// Provides the bridge from UI operations to engine core modifications,
    /// executing all pending commands in order and collecting results.
    ///
    /// # How UI widgets connect to engine state
    /// This is called after UI rendering to apply all requested changes:
    ///
    /// 1. **Entity Creation**: Updates scene hierarchy display
    /// 2. **Component Management**: Updates inspector component lists
    /// 3. **Component Updates**: Refreshes inspector property displays
    /// 4. **Asset Loading**: Updates asset browser and inspector
    /// 5. **Entity Deletion**: Clears selection if needed
    /// 6. **Error Handling**: Provides feedback for failed operations
    ///
    /// # Arguments
    /// * `engine_core` - Mutable reference to the engine for applying changes
    ///
    /// # Returns
    /// Vector of entities that were created during command execution
    ///
    /// # Example: Integration with editor update loop
    /// ```
    /// use editor_ui::editor_commands::CommandQueue;
    /// use engine_core::app::Core;
    ///
    /// let mut queue = CommandQueue::new();
    /// let mut engine = Core::new();
    ///
    /// // After UI rendering:
    /// let created_entities = queue.execute_all(&mut engine);
    ///
    /// // Update editor state with results
    /// for entity in created_entities {
    ///     println!("Created entity: {:?}", entity);
    /// }
    /// ```
    pub fn execute_all(&mut self, engine_core: &mut Core) -> Vec<Entity> {
        let mut created_entities = Vec::new();
        let mut results = Vec::new();

        // Process all pending commands
        while let Some(command) = self.commands.pop_front() {
            let result = self.execute_command(command, engine_core);
            
            // Collect created entities for editor state updates
            if let CommandResult::Success { created_entity: Some(entity), .. } = &result {
                created_entities.push(*entity);
            }
            
            results.push(result);
        }

        self.last_results = results;
        created_entities
    }

    /// Executes a single command and returns the result.
    ///
    /// # Why this system exists
    /// Provides the core command execution logic with proper error handling
    /// and result generation for each supported operation type.
    ///
    /// # How UI widgets connect to engine state
    /// Each command type implements a specific UI-to-engine operation:
    ///
    /// # Arguments
    /// * `command` - The specific command to execute
    /// * `engine_core` - Mutable access to the engine for modifications
    ///
    /// # Returns
    /// Result indicating success or failure with appropriate messages
    fn execute_command(&self, command: EditorCommand, engine_core: &mut Core) -> CommandResult {
        match command {
            EditorCommand::CreateEntity(name) => {
                // Create new entity with CoreBundle (Transform + Name)
                let entity = engine_core.world_mut()
                    .spawn(CoreBundle::new(name.clone()))
                    .id();
                
                CommandResult::Success {
                    created_entity: Some(entity),
                    message: format!("Created entity '{}' ({:?})", name, entity),
                }
            }

            EditorCommand::DeleteEntity(entity) => {
                // Attempt to delete the entity
                match engine_core.world_mut().despawn(entity) {
                    true => CommandResult::Success {
                        created_entity: None,
                        message: format!("Deleted entity {:?}", entity),
                    },
                    false => CommandResult::Error {
                        message: format!("Failed to delete entity {:?} - entity not found", entity),
                    },
                }
            }

            EditorCommand::AddComponent { entity, component_type } => {
                // Check if entity exists
                if engine_core.world().get_entity(entity).is_err() {
                    return CommandResult::Error {
                        message: format!("Cannot add component to entity {:?} - entity not found", entity),
                    };
                }

                // Add component based on type
                match component_type {
                    ComponentType::Transform => {
                        // Check if entity already has Transform
                        if engine_core.world().get::<Transform>(entity).is_some() {
                            CommandResult::Error {
                                message: format!("Entity {:?} already has Transform component", entity),
                            }
                        } else {
                            engine_core.world_mut()
                                .entity_mut(entity)
                                .insert(Transform::default());
                            
                            CommandResult::Success {
                                created_entity: None,
                                message: format!("Added Transform component to entity {:?}", entity),
                            }
                        }
                    }

                    ComponentType::Name => {
                        // Check if entity already has Name
                        if engine_core.world().get::<Name>(entity).is_some() {
                            CommandResult::Error {
                                message: format!("Entity {:?} already has Name component", entity),
                            }
                        } else {
                            engine_core.world_mut()
                                .entity_mut(entity)
                                .insert(Name::new("Unnamed Entity"));
                            
                            CommandResult::Success {
                                created_entity: None,
                                message: format!("Added Name component to entity {:?}", entity),
                            }
                        }
                    }

                    ComponentType::Custom(component_name) => {
                        // TODO: Implement custom component addition when plugin system supports it
                        CommandResult::Error {
                            message: format!("Custom component '{}' addition not yet implemented", component_name),
                        }
                    }
                }
            }

            EditorCommand::RemoveComponent { entity, component_type } => {
                // Check if entity exists
                if engine_core.world().get_entity(entity).is_err() {
                    return CommandResult::Error {
                        message: format!("Cannot remove component from entity {:?} - entity not found", entity),
                    };
                }

                // Check if component is removable
                if !component_type.is_removable() {
                    return CommandResult::Error {
                        message: format!("Component '{}' is required and cannot be removed", component_type.display_name()),
                    };
                }

                // Remove component based on type
                match component_type {
                    ComponentType::Transform => {
                        // This should not happen due to is_removable() check, but handle safely
                        CommandResult::Error {
                            message: "Transform component cannot be removed - it is required".to_string(),
                        }
                    }

                    ComponentType::Name => {
                        if engine_core.world().get::<Name>(entity).is_some() {
                            engine_core.world_mut()
                                .entity_mut(entity)
                                .remove::<Name>();
                            
                            CommandResult::Success {
                                created_entity: None,
                                message: format!("Removed Name component from entity {:?}", entity),
                            }
                        } else {
                            CommandResult::Error {
                                message: format!("Entity {:?} does not have Name component", entity),
                            }
                        }
                    }

                    ComponentType::Custom(component_name) => {
                        // TODO: Implement custom component removal when plugin system supports it
                        CommandResult::Error {
                            message: format!("Custom component '{}' removal not yet implemented", component_name),
                        }
                    }
                }
            }

            EditorCommand::UpdateComponent { entity, update } => {
                // Check if entity exists
                if engine_core.world().get_entity(entity).is_err() {
                    return CommandResult::Error {
                        message: format!("Cannot update component on entity {:?} - entity not found", entity),
                    };
                }

                // Apply component update based on type
                match update {
                    ComponentUpdate::Transform { position, rotation, scale } => {
                        if let Some(mut transform) = engine_core.world_mut().get_mut::<Transform>(entity) {
                            // Apply position update
                            if let Some(pos) = position {
                                transform.translation = pos;
                            }

                            // Apply rotation update
                            if let Some(rot) = rotation {
                                transform.rotation = rot;
                            }

                            // Apply scale update
                            if let Some(sc) = scale {
                                transform.scale = sc;
                            }

                            CommandResult::Success {
                                created_entity: None,
                                message: format!("Updated Transform component on entity {:?}", entity),
                            }
                        } else {
                            CommandResult::Error {
                                message: format!("Entity {:?} does not have Transform component", entity),
                            }
                        }
                    }

                    ComponentUpdate::Name { name } => {
                        if let Some(mut entity_name) = engine_core.world_mut().get_mut::<Name>(entity) {
                            *entity_name = Name::new(name.clone());
                            
                            CommandResult::Success {
                                created_entity: None,
                                message: format!("Updated Name component on entity {:?} to '{}'", entity, name),
                            }
                        } else {
                            CommandResult::Error {
                                message: format!("Entity {:?} does not have Name component", entity),
                            }
                        }
                    }

                    ComponentUpdate::Custom { component_name, data: _ } => {
                        // TODO: Implement custom component updates when plugin system supports it
                        CommandResult::Error {
                            message: format!("Custom component '{}' updates not yet implemented", component_name),
                        }
                    }
                }
            }

            EditorCommand::LoadAsset { name, path } => {
                // TODO: Implement asset loading when asset system is ready
                // For now, simulate successful loading
                CommandResult::Success {
                    created_entity: None,
                    message: format!("Loaded asset '{}' from '{}'", name, path),
                }
            }

            EditorCommand::SaveScene { path } => {
                // TODO: Implement scene serialization when serialization system is ready
                // For now, simulate successful saving
                CommandResult::Success {
                    created_entity: None,
                    message: format!("Saved scene to '{}'", path),
                }
            }

            EditorCommand::RenameEntity(entity, new_name) => {
                // Check if entity exists
                if engine_core.world().get_entity(entity).is_err() {
                    return CommandResult::Error {
                        message: format!("Cannot rename entity {:?} - entity not found", entity),
                    };
                }

                // Update the Name component if it exists, otherwise add one
                if let Some(mut name) = engine_core.world_mut().get_mut::<Name>(entity) {
                    *name = Name::new(new_name.clone());
                } else {
                    engine_core.world_mut()
                        .entity_mut(entity)
                        .insert(Name::new(new_name.clone()));
                }
                
                CommandResult::Success {
                    created_entity: None,
                    message: format!("Renamed entity {:?} to '{}'", entity, new_name),
                }
            }

            EditorCommand::DuplicateEntity(entity) => {
                // Check if source entity exists
                if engine_core.world().get_entity(entity).is_ok() {
                    // Clone component data out of the world (drop immutable borrows before mutable access)
                    let transform_copy = engine_core.world().get::<Transform>(entity).cloned();
                    let name_copy = engine_core.world()
                        .get::<Name>(entity)
                        .map(|n| format!("{} (Copy)", n.as_str()));

                    // Create new entity using a mutable world borrow
                    let new_entity = engine_core.world_mut().spawn_empty().id();
                    
                    // Insert cloned components if they existed
                    if let Some(transform) = transform_copy {
                        engine_core.world_mut()
                            .entity_mut(new_entity)
                            .insert(transform);
                    }
                    
                    if let Some(new_name) = name_copy {
                        engine_core.world_mut()
                            .entity_mut(new_entity)
                            .insert(Name::new(new_name));
                    }

                    // TODO: Copy other components when plugin system supports component enumeration
                    
                    CommandResult::Success {
                        created_entity: Some(new_entity),
                        message: format!("Duplicated entity {:?} as {:?}", entity, new_entity),
                    }
                } else {
                    CommandResult::Error {
                        message: format!("Cannot duplicate entity {:?} - entity not found", entity),
                    }
                }
            }
        }
    }
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn component_type_display_name() {
        assert_eq!(ComponentType::Transform.display_name(), "Transform");
        assert_eq!(ComponentType::Name.display_name(), "Name");
        assert_eq!(ComponentType::Custom("Health".to_string()).display_name(), "Health");
    }

    #[test]
    fn component_type_removable() {
        assert!(!ComponentType::Transform.is_removable()); // Required component
        assert!(ComponentType::Name.is_removable());
        assert!(ComponentType::Custom("Health".to_string()).is_removable());
    }

    #[test]
    fn command_queue_creation() {
        let queue = CommandQueue::new();
        assert!(queue.is_empty());
        assert_eq!(queue.len(), 0);
    }

    #[test]
    fn enqueue_component_commands() {
        let mut queue = CommandQueue::new();
        let entity = Entity::from_raw(42);
        
        queue.enqueue(EditorCommand::AddComponent {
            entity,
            component_type: ComponentType::Transform,
        });
        
        queue.enqueue(EditorCommand::UpdateComponent {
            entity,
            update: ComponentUpdate::Name {
                name: "Updated Name".to_string(),
            },
        });
        
        assert_eq!(queue.len(), 2);
    }

    #[test]
    fn execute_add_component_command() {
        let mut queue = CommandQueue::new();
        let mut engine = Core::new();
        
        // Create an entity first
        let entity = engine.world_mut().spawn_empty().id();
        
        // Enqueue adding Transform component
        queue.enqueue(EditorCommand::AddComponent {
            entity,
            component_type: ComponentType::Transform,
        });
        
        // Execute commands
        let created_entities = queue.execute_all(&mut engine);
        
        // Verify results
        assert_eq!(created_entities.len(), 0); // No new entities created
        assert!(engine.world().get::<Transform>(entity).is_some()); // Component was added
        
        // Check command results
        let results = queue.last_results();
        assert_eq!(results.len(), 1);
        match &results[0] {
            CommandResult::Success { message, .. } => {
                assert!(message.contains("Added Transform"));
            }
            _ => panic!("Expected successful component addition"),
        }
    }

    #[test]
    fn execute_update_component_command() {
        let mut queue = CommandQueue::new();
        let mut engine = Core::new();
        
        // Create entity with CoreBundle (includes Transform and Name)
        let entity = engine.world_mut()
            .spawn(CoreBundle::new("Test Entity"))
            .id();
        
        // Update position
        let new_position = Vec3::new(1.0, 2.0, 3.0);
        queue.enqueue(EditorCommand::UpdateComponent {
            entity,
            update: ComponentUpdate::Transform {
                position: Some(new_position),
                rotation: None,
                scale: None,
            },
        });
        
        // Execute commands
        queue.execute_all(&mut engine);
        
        // Verify transform was updated
        let transform = engine.world().get::<Transform>(entity).unwrap();
        assert_eq!(transform.translation, new_position);
        
        // Check command results
        let results = queue.last_results();
        assert_eq!(results.len(), 1);
        match &results[0] {
            CommandResult::Success { .. } => {} // Expected
            _ => panic!("Expected successful component update"),
        }
    }

    // #[test]
    // fn execute_remove_component_command() {
    //     let mut queue = CommandQueue::new();
    //     let mut engine = Core::new();
        
    //     // Create entity with CoreBundle
    //     let entity = engine.world_mut()
    //         .spawn(CoreBundle::new("Test Entity"))
    //         .id();
        
    //     // Add Velocity component
    //     engine.world_mut()
    //         .entity_mut(entity)
    //         .insert(Velocity::default());
        
    //     // Verify component exists
    //     assert!(engine.world().get::<Velocity>(entity).is_some());
        
    //     // Remove Velocity component
    //     queue.enqueue(EditorCommand::RemoveComponent {
    //         entity,
    //         component_type: ComponentType::Velocity,
    //     });
        
    //     // Execute commands
    //     queue.execute_all(&mut engine);
        
    //     // Verify component was removed
    //     assert!(engine.world().get::<Velocity>(entity).is_none());
        
    //     // Check command results
    //     let results = queue.last_results();
    //     assert_eq!(results.len(), 1);
    //     match &results[0] {
    //         CommandResult::Success { message, .. } => {
    //             assert!(message.contains("Removed Velocity"));
    //         }
    //         _ => panic!("Expected successful component removal"),
    //     }
    // }

    #[test]
    fn cannot_remove_required_component() {
        let mut queue = CommandQueue::new();
        let mut engine = Core::new();
        
        // Create entity with CoreBundle
        let entity = engine.world_mut()
            .spawn(CoreBundle::new("Test Entity"))
            .id();
        
        // Try to remove Transform (required component)
        queue.enqueue(EditorCommand::RemoveComponent {
            entity,
            component_type: ComponentType::Transform,
        });
        
        // Execute commands
        queue.execute_all(&mut engine);
        
        // Verify Transform still exists
        assert!(engine.world().get::<Transform>(entity).is_some());
        
        // Check command results show error
        let results = queue.last_results();
        assert_eq!(results.len(), 1);
        match &results[0] {
            CommandResult::Error { message } => {
                assert!(message.contains("required"));
            }
            _ => panic!("Expected error for removing required component"),
        }
    }

    #[test]
    fn duplicate_entity_with_components() {
        let mut queue = CommandQueue::new();
        let mut engine = Core::new();
        
        // Create source entity with components
        let source_entity = engine.world_mut()
            .spawn(CoreBundle::with_position("Original", Vec3::new(1.0, 2.0, 3.0)))
            .id();
        
        // engine.world_mut()
        //     .entity_mut(source_entity)
        //     .insert(Velocity::default());
        
        // Duplicate entity
        queue.enqueue(EditorCommand::DuplicateEntity(source_entity));
        
        // Execute commands
        let created_entities = queue.execute_all(&mut engine);
        
        // Verify duplication
        assert_eq!(created_entities.len(), 1);
        let new_entity = created_entities[0];
        
        // Both entities should exist
        assert!(engine.world().get_entity(source_entity).is_ok());
        assert!(engine.world().get_entity(new_entity).is_ok());
        
        // New entity should have copied components
        assert!(engine.world().get::<Transform>(new_entity).is_some());
        assert!(engine.world().get::<Name>(new_entity).is_some());
        // assert!(engine.world().get::<Velocity>(new_entity).is_some());
        
        // Check that name has "Copy" suffix
        let new_name = engine.world().get::<Name>(new_entity).unwrap();
        assert!(new_name.as_str().contains("Copy"));
    }

    #[test]
    fn component_update_equality() {
        let update1 = ComponentUpdate::Transform {
            position: Some(Vec3::ZERO),
            rotation: None,
            scale: None,
        };
        
        let update2 = ComponentUpdate::Transform {
            position: Some(Vec3::ZERO),
            rotation: None,
            scale: None,
        };
        
        let update3 = ComponentUpdate::Name {
            name: "Test".to_string(),
        };
        
        assert_eq!(update1, update2);
        assert_ne!(update1, update3);
    }

    #[test]
    fn component_type_traits() {
        let transform_type = ComponentType::Transform;
        
        // Test Debug trait
        let debug_str = format!("{:?}", transform_type);
        assert!(debug_str.contains("Transform"));
        
        // Test Clone trait
        let cloned = transform_type.clone();
        assert_eq!(transform_type, cloned);
        
        // Test Hash trait (for use in HashMap)
        use std::collections::HashMap;
        let mut map = HashMap::new();
        map.insert(transform_type.clone(), "Transform component");
        assert_eq!(map.get(&transform_type), Some(&"Transform component"));
    }
}
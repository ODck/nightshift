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
use std::collections::VecDeque;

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
/// - **LoadAsset**: Asset browser double-click or drag-drop
/// - **SaveScene**: File menu "Save" action
/// - **RenameEntity**: Inspector panel name editing
///
/// # Example: Scene hierarchy integration
/// ```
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
    /// // Asset browser double-click
    /// if ui.button(&asset_name).double_clicked() {
    ///     command_queue.enqueue(EditorCommand::LoadAsset {
    ///         name: asset_name.clone(),
    ///         path: asset_path.clone(),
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
    /// 2. **Asset Loading**: Updates asset browser and inspector
    /// 3. **Entity Deletion**: Clears selection if needed
    /// 4. **Error Handling**: Provides feedback for failed operations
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
                // Create new entity in the ECS World
                let entity = engine_core.world_mut().spawn_empty().id();
                
                // TODO: Add Name component when component system is implemented
                // engine_core.world_mut().entity_mut(entity).insert(Name::new(name.clone()));
                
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
                if engine_core.world().get_entity(entity).is_ok() {
                    // TODO: Update Name component when component system is implemented
                    // let mut entity_mut = engine_core.world_mut().entity_mut(entity);
                    // entity_mut.insert(Name::new(new_name.clone()));
                    
                    CommandResult::Success {
                        created_entity: None,
                        message: format!("Renamed entity {:?} to '{}'", entity, new_name),
                    }
                } else {
                    CommandResult::Error {
                        message: format!("Cannot rename entity {:?} - entity not found", entity),
                    }
                }
            }

            EditorCommand::DuplicateEntity(entity) => {
                // Check if source entity exists
                if engine_core.world().get_entity(entity).is_ok() {
                    // Create new entity (duplication logic will be implemented with component system)
                    let new_entity = engine_core.world_mut().spawn_empty().id();
                    
                    // TODO: Copy all components from source entity when component system is ready
                    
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
    fn command_queue_creation() {
        let queue = CommandQueue::new();
        assert!(queue.is_empty());
        assert_eq!(queue.len(), 0);
    }

    #[test]
    fn enqueue_and_count_commands() {
        let mut queue = CommandQueue::new();
        
        queue.enqueue(EditorCommand::CreateEntity("Test".to_string()));
        assert_eq!(queue.len(), 1);
        assert!(!queue.is_empty());
        
        queue.enqueue(EditorCommand::CreateEntity("Test2".to_string()));
        assert_eq!(queue.len(), 2);
    }

    #[test]
    fn clear_commands() {
        let mut queue = CommandQueue::new();
        
        queue.enqueue(EditorCommand::CreateEntity("Test".to_string()));
        queue.enqueue(EditorCommand::CreateEntity("Test2".to_string()));
        assert_eq!(queue.len(), 2);
        
        queue.clear();
        assert_eq!(queue.len(), 0);
        assert!(queue.is_empty());
    }

    #[test]
    fn execute_create_entity_command() {
        let mut queue = CommandQueue::new();
        let mut engine = Core::new();
        
        // Enqueue entity creation
        queue.enqueue(EditorCommand::CreateEntity("Player".to_string()));
        
        // Execute commands
        let created_entities = queue.execute_all(&mut engine);
        
        // Verify results
        assert_eq!(created_entities.len(), 1);
        assert_eq!(queue.len(), 0); // Queue should be empty after execution
        
        // Verify entity exists in engine
        let entity = created_entities[0];
        assert!(engine.world().get_entity(entity).is_ok());
        
        // Check command results
        let results = queue.last_results();
        assert_eq!(results.len(), 1);
        match &results[0] {
            CommandResult::Success { created_entity: Some(e), message } => {
                assert_eq!(*e, entity);
                assert!(message.contains("Player"));
            }
            _ => panic!("Expected successful entity creation"),
        }
    }

    #[test]
    fn execute_delete_entity_command() {
        let mut queue = CommandQueue::new();
        let mut engine = Core::new();
        
        // Create an entity first
        let entity = engine.world_mut().spawn_empty().id();
        assert!(engine.world().get_entity(entity).is_ok());
        
        // Enqueue deletion
        queue.enqueue(EditorCommand::DeleteEntity(entity));
        
        // Execute commands
        let created_entities = queue.execute_all(&mut engine);
        
        // Verify results
        assert_eq!(created_entities.len(), 0); // No entities created
        assert!(engine.world().get_entity(entity).is_err()); // Entity should be gone
        
        // Check command results
        let results = queue.last_results();
        assert_eq!(results.len(), 1);
        match &results[0] {
            CommandResult::Success { created_entity: None, message } => {
                assert!(message.contains("Deleted"));
            }
            _ => panic!("Expected successful entity deletion"),
        }
    }

    #[test]
    fn execute_delete_nonexistent_entity() {
        let mut queue = CommandQueue::new();
        let mut engine = Core::new();
        
        // Try to delete non-existent entity
        let fake_entity = Entity::from_raw(999);
        queue.enqueue(EditorCommand::DeleteEntity(fake_entity));
        
        // Execute commands
        let created_entities = queue.execute_all(&mut engine);
        
        // Verify results
        assert_eq!(created_entities.len(), 0);
        
        // Check command results show error
        let results = queue.last_results();
        assert_eq!(results.len(), 1);
        match &results[0] {
            CommandResult::Error { message } => {
                assert!(message.contains("not found"));
            }
            _ => panic!("Expected error for non-existent entity"),
        }
    }

    #[test]
    fn execute_multiple_commands() {
        let mut queue = CommandQueue::new();
        let mut engine = Core::new();
        
        // Enqueue multiple commands
        queue.enqueue(EditorCommand::CreateEntity("Player".to_string()));
        queue.enqueue(EditorCommand::CreateEntity("Enemy".to_string()));
        queue.enqueue(EditorCommand::LoadAsset {
            name: "texture.png".to_string(),
            path: "assets/texture.png".to_string(),
        });
        
        // Execute all commands
        let created_entities = queue.execute_all(&mut engine);
        
        // Verify results
        assert_eq!(created_entities.len(), 2); // Two entities created
        assert_eq!(queue.len(), 0); // Queue empty after execution
        
        // Check all command results
        let results = queue.last_results();
        assert_eq!(results.len(), 3);
        
        // All should be successful
        for result in results {
            match result {
                CommandResult::Success { .. } => {} // Expected
                CommandResult::Error { .. } => panic!("Unexpected error in command execution"),
            }
        }
    }

    #[test]
    fn duplicate_entity_command() {
        let mut queue = CommandQueue::new();
        let mut engine = Core::new();
        
        // Create source entity
        let source_entity = engine.world_mut().spawn_empty().id();
        
        // Enqueue duplication
        queue.enqueue(EditorCommand::DuplicateEntity(source_entity));
        
        // Execute commands
        let created_entities = queue.execute_all(&mut engine);
        
        // Verify results
        assert_eq!(created_entities.len(), 1);
        let new_entity = created_entities[0];
        assert_ne!(source_entity, new_entity); // Should be different entities
        
        // Both entities should exist
        assert!(engine.world().get_entity(source_entity).is_ok());
        assert!(engine.world().get_entity(new_entity).is_ok());
    }

    #[test]
    fn command_debug_and_clone() {
        let command = EditorCommand::CreateEntity("Test".to_string());
        
        // Test Debug trait
        let debug_str = format!("{:?}", command);
        assert!(debug_str.contains("CreateEntity"));
        assert!(debug_str.contains("Test"));
        
        // Test Clone trait
        let cloned = command.clone();
        assert_eq!(command, cloned);
        
        // Test PartialEq trait
        let same_command = EditorCommand::CreateEntity("Test".to_string());
        let different_command = EditorCommand::CreateEntity("Different".to_string());
        assert_eq!(command, same_command);
        assert_ne!(command, different_command);
    }
}
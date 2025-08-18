//! Editor-specific state management for Nightshift editor.
//!
//! This module provides the EditorState struct and related functionality
//! for managing editor-only concerns like entity selection, asset browsing,
//! and viewport control.
//!
//! # Why this system exists
//! Editor state needs to be separate from engine core to maintain clean
//! boundaries between runtime engine functionality and editor-specific features.
//!
//! # How it interacts with engine core
//! EditorState references entities from the engine's ECS World but doesn't
//! directly modify the world - instead it tracks selection and other UI state
//! that editor panels use to interact with the engine.

use bevy_ecs::entity::Entity;
use std::collections::HashMap;
use crate::editor_commands::CommandQueue;
use engine_core::app::Core;

/// Editor-specific state that extends the core App functionality.
///
/// # Why this system exists
/// Provides editor-only features like entity selection, asset management,
/// and viewport control without polluting the core engine API or introducing
/// editor dependencies into runtime applications.
///
/// # How it interacts with engine core
/// - References entities in the engine's ECS World for selection and inspection
/// - Maintains asset registry for browser display and loading operations
/// - Tracks editor camera and viewport state independent of game cameras
/// - Provides play/pause state for editor simulation control
/// - Uses command queue for safe UI-to-engine communication
///
/// # Example: Basic editor state usage with command queue
/// ```
/// use editor_ui::editor_state::EditorState;
/// use editor_ui::editor_commands::EditorCommand;
/// use bevy_ecs::entity::Entity;
/// use engine_core::app::Core;
///
/// let mut editor_state = EditorState::default();
/// let mut engine = Core::new();
///
/// // UI widgets enqueue commands
/// editor_state.command_queue_mut().enqueue(
///     EditorCommand::CreateEntity("Player".to_string())
/// );
///
/// // Execute commands after UI rendering
/// let created_entities = editor_state.execute_commands(&mut engine);
/// assert_eq!(created_entities.len(), 1);
///
/// // Entity selection
/// if let Some(entity) = created_entities.first() {
///     editor_state.select_entity(*entity);
///     assert_eq!(editor_state.selected_entity(), Some(*entity));
/// }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct EditorState {
    /// Currently selected entity for inspector editing
    selected_entity: Option<Entity>,
    /// Asset file paths for browser display and loading
    assets: HashMap<String, String>,
    /// Editor camera position for viewport rendering
    camera_position: glam::Vec3,
    /// Whether the editor is in play mode (running game systems)
    is_playing: bool,
    /// Command queue for batching editor operations
    command_queue: CommandQueue,
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            selected_entity: None,
            assets: HashMap::new(),
            camera_position: glam::Vec3::new(0.0, 0.0, 5.0),
            is_playing: false,
            command_queue: CommandQueue::default(),
        }
    }
}

impl EditorState {
    /// Creates a new EditorState with default settings.
    ///
    /// # Why this system exists
    /// Provides explicit initialization for editor state with
    /// sensible defaults for camera position and initial state.
    pub fn new() -> Self {
        Self::default()
    }

    /// Gets the currently selected entity for inspector editing.
    ///
    /// # Why this system exists
    /// Editor UI panels need to know which entity is being inspected
    /// to display and modify its components appropriately.
    ///
    /// # How UI widgets connect to engine state
    /// Scene hierarchy and inspector panels use this to:
    /// - Highlight selected entities in the scene tree
    /// - Display component data in the inspector
    /// - Enable context-sensitive operations
    ///
    /// # Returns
    /// `Some(Entity)` if an entity is selected, `None` otherwise.
    pub fn selected_entity(&self) -> Option<Entity> {
        self.selected_entity
    }

    /// Sets the currently selected entity for inspector editing.
    ///
    /// # Why this system exists
    /// Editor UI needs to track which entity is being inspected
    /// and edited in the properties panel.
    ///
    /// # How it interacts with engine core
    /// The selected entity ID references an entity in the engine's ECS World,
    /// allowing the inspector to query and modify its components through
    /// the command queue system.
    ///
    /// # Arguments
    /// * `entity` - The entity to select for editing
    ///
    /// # Example: Entity selection workflow in scene hierarchy
    /// ```
    /// use editor_ui::editor_state::EditorState;
    /// use bevy_ecs::entity::Entity;
    ///
    /// let mut editor_state = EditorState::new();
    /// let entity = Entity::from_raw(42);
    ///
    /// // UI widget responds to click
    /// editor_state.select_entity(entity);
    /// assert_eq!(editor_state.selected_entity(), Some(entity));
    ///
    /// // Inspector panel now shows this entity's components
    /// ```
    pub fn select_entity(&mut self, entity: Entity) {
        self.selected_entity = Some(entity);
    }

    /// Clears the entity selection.
    ///
    /// # Why this system exists
    /// Editor needs to be able to deselect entities when clicking
    /// on empty space or when the selected entity is deleted.
    ///
    /// # How UI widgets connect to engine state
    /// Triggered by:
    /// - Clicking empty space in viewport
    /// - Selected entity deletion
    /// - Escape key press
    /// - Scene clear operations
    pub fn clear_selection(&mut self) {
        self.selected_entity = None;
    }

    /// Gets read-only access to the asset registry.
    ///
    /// # Why this system exists
    /// Asset browser and other UI panels need to display available
    /// assets without being able to modify the registry directly.
    ///
    /// # How UI widgets connect to engine state
    /// Asset browser uses this to:
    /// - Display file listings with proper icons
    /// - Show asset metadata and thumbnails
    /// - Enable drag-drop operations to scene hierarchy
    pub fn assets(&self) -> &HashMap<String, String> {
        &self.assets
    }

    /// Adds an asset to the editor's asset registry.
    ///
    /// # Why this system exists
    /// Asset browser needs to display available assets for
    /// loading into the scene or assigning to entities.
    ///
    /// # How UI widgets connect to engine state
    /// Asset discovery and import workflows use this to:
    /// - Register newly found files during directory scanning
    /// - Add imported assets to the project registry
    /// - Update asset browser display after file operations
    ///
    /// # Arguments
    /// * `name` - Display name for the asset browser
    /// * `path` - File path for loading the asset
    ///
    /// # Example: Asset registration from file scanner
    /// ```
    /// use editor_ui::editor_state::EditorState;
    ///
    /// let mut editor_state = EditorState::new();
    /// editor_state.add_asset(
    ///     "player_texture.png".to_string(),
    ///     "assets/textures/player.png".to_string()
    /// );
    ///
    /// assert!(editor_state.get_asset_path("player_texture.png").is_some());
    /// ```
    pub fn add_asset(&mut self, name: String, path: String) {
        self.assets.insert(name, path);
    }

    /// Removes an asset from the registry.
    ///
    /// # Why this system exists
    /// Asset management needs to support removing assets that
    /// are no longer available or needed in the project.
    ///
    /// # How UI widgets connect to engine state
    /// Asset browser cleanup operations use this to:
    /// - Remove deleted files from the registry
    /// - Clean up after asset move/rename operations
    /// - Support asset exclusion workflows
    ///
    /// # Returns
    /// The path of the removed asset, or `None` if not found.
    pub fn remove_asset(&mut self, name: &str) -> Option<String> {
        self.assets.remove(name)
    }

    /// Gets the file path for a named asset.
    ///
    /// # Why this system exists
    /// Asset loading operations need to resolve asset names
    /// to actual file paths for loading into the engine.
    ///
    /// # How UI widgets connect to engine state
    /// Asset browser and inspector use this to:
    /// - Resolve asset references for loading commands
    /// - Display full paths in tooltips
    /// - Validate asset availability before operations
    ///
    /// # Arguments
    /// * `name` - Asset name as displayed in the browser
    ///
    /// # Returns
    /// The file path if the asset exists, `None` otherwise.
    pub fn get_asset_path(&self, name: &str) -> Option<&String> {
        self.assets.get(name)
    }

    /// Gets the current editor camera position.
    ///
    /// # Why this system exists
    /// Editor viewport rendering needs independent camera control
    /// separate from any game cameras in the scene.
    ///
    /// # How UI widgets connect to engine state
    /// Viewport controls use this to:
    /// - Display current camera position in UI
    /// - Implement camera movement widgets
    /// - Save/restore viewport states
    pub fn camera_position(&self) -> glam::Vec3 {
        self.camera_position
    }

    /// Sets the editor camera position for viewport rendering.
    ///
    /// # Why this system exists
    /// Editor viewport needs independent camera control
    /// separate from any game cameras in the scene.
    ///
    /// # How UI widgets connect to engine state
    /// Viewport controls use this to:
    /// - Update camera from mouse/keyboard input
    /// - Implement "focus on entity" operations
    /// - Restore saved viewport positions
    ///
    /// # Arguments
    /// * `position` - New camera position in world space
    pub fn set_camera_position(&mut self, position: glam::Vec3) {
        self.camera_position = position;
    }

    /// Gets whether the editor is currently in play mode.
    ///
    /// # Why this system exists
    /// Editor UI needs to display the current simulation state
    /// and enable/disable editing capabilities accordingly.
    ///
    /// # How UI widgets connect to engine state
    /// Play controls and inspector use this to:
    /// - Show appropriate play/pause button states
    /// - Disable entity editing during gameplay
    /// - Switch between edit and runtime camera systems
    pub fn is_playing(&self) -> bool {
        self.is_playing
    }

    /// Toggles between edit and play mode.
    ///
    /// # Why this system exists
    /// Editor needs to switch between editing (where entities can be
    /// modified) and play mode (where game systems run normally).
    ///
    /// # How UI widgets connect to engine state
    /// Play controls use this to:
    /// - Implement play/pause button functionality
    /// - Handle spacebar or F5 shortcuts
    /// - Switch editor modes during testing
    ///
    /// # Example: Play mode control in viewport
    /// ```
    /// use editor_ui::editor_state::EditorState;
    ///
    /// let mut editor_state = EditorState::new();
    /// assert!(!editor_state.is_playing());
    ///
    /// // UI button click toggles mode
    /// editor_state.toggle_play_mode();
    /// assert!(editor_state.is_playing());
    ///
    /// // Another click toggles back
    /// editor_state.toggle_play_mode();
    /// assert!(!editor_state.is_playing());
    /// ```
    pub fn toggle_play_mode(&mut self) {
        self.is_playing = !self.is_playing;
    }

    /// Sets play mode state explicitly.
    ///
    /// # Why this system exists
    /// Editor UI needs precise control over play mode state,
    /// not just toggling between states.
    ///
    /// # How UI widgets connect to engine state
    /// Used by:
    /// - Separate play and stop buttons
    /// - Scene loading operations that reset to edit mode
    /// - Error recovery that forces edit mode
    ///
    /// # Arguments
    /// * `playing` - Whether the editor should be in play mode
    pub fn set_play_mode(&mut self, playing: bool) {
        self.is_playing = playing;
    }

    /// Scans a directory and adds assets to the registry.
    ///
    /// # Why this system exists
    /// Editor asset browser needs to discover available assets
    /// in the project directory structure automatically.
    ///
    /// # How UI widgets connect to engine state
    /// Asset browser uses this to:
    /// - Populate initial asset listings
    /// - Refresh asset browser after file system changes
    /// - Import new assets from external directories
    ///
    /// # Arguments
    /// * `asset_dir` - Base directory to scan for assets
    ///
    /// # Example: Asset scanning from browser refresh
    /// ```
    /// use editor_ui::editor_state::EditorState;
    ///
    /// let mut editor_state = EditorState::new();
    /// // In real usage: editor_state.scan_assets_directory("assets/");
    /// // For testing, manually add some assets
    /// editor_state.add_asset("test.png".to_string(), "assets/test.png".to_string());
    /// assert_eq!(editor_state.assets().len(), 1);
    /// ```
    pub fn scan_assets_directory(&mut self, asset_dir: &str) {
        // TODO: Implement directory scanning with proper file system integration
        // For now, add some example assets for testing UI functionality
        self.add_asset(
            "example_texture.png".to_string(),
            format!("{}/textures/example.png", asset_dir),
        );
        self.add_asset(
            "example_model.gltf".to_string(),
            format!("{}/models/example.gltf", asset_dir),
        );
        self.add_asset(
            "example_audio.ogg".to_string(),
            format!("{}/audio/example.ogg", asset_dir),
        );
    }

    /// Gets read-only access to the command queue for status display.
    ///
    /// # Why this system exists
    /// UI status bars and debug panels need to display pending operation
    /// counts and command execution results without modifying the queue.
    ///
    /// # How UI widgets connect to engine state
    /// Status displays use this to:
    /// - Show pending operation counts
    /// - Display recent command results
    /// - Provide feedback about system activity
    pub fn command_queue(&self) -> &CommandQueue {
        &self.command_queue
    }

    /// Gets mutable access to the command queue for UI operations.
    ///
    /// # Why this system exists
    /// Editor UI widgets need to enqueue commands for batch processing
    /// by the engine core, avoiding borrowing conflicts during rendering.
    ///
    /// # How UI widgets connect to engine state
    /// This is the primary method for UI widgets to request engine operations:
    ///
    /// ```rust
    /// // Scene hierarchy "Add Entity" button
    /// if ui.button("Add Entity").clicked() {
    ///     editor_state.command_queue_mut().enqueue(
    ///         EditorCommand::CreateEntity("New Entity".to_string())
    ///     );
    /// }
    ///
    /// // Asset browser double-click to load
    /// if ui.button(&asset_name).double_clicked() {
    ///     editor_state.command_queue_mut().enqueue(
    ///         EditorCommand::LoadAsset {
    ///             name: asset_name.clone(),
    ///             path: asset_path.clone(),
    ///         }
    ///     );
    /// }
    /// ```
    pub fn command_queue_mut(&mut self) -> &mut CommandQueue {
        &mut self.command_queue
    }

    /// Executes all pending commands and returns created entities.
    ///
    /// # Why this system exists
    /// Applies all enqueued commands to the engine core,
    /// updating the world state based on editor actions.
    ///
    /// # How UI widgets connect to engine state
    /// This completes the UI-to-engine workflow:
    ///
    /// 1. **UI Phase**: Widgets enqueue commands during rendering
    /// 2. **Execute Phase**: This method applies commands to engine
    /// 3. **Update Phase**: Created entities update editor state for next frame
    ///
    /// # Arguments
    /// * `engine_core` - Mutable reference to the core engine instance
    ///
    /// # Returns
    /// Vector of entities that were created by the executed commands
    ///
    /// # Example: Complete editor update cycle
    /// ```
    /// use editor_ui::editor_state::EditorState;
    /// use editor_ui::editor_commands::EditorCommand;
    /// use engine_core::app::Core;
    ///
    /// let mut editor_state = EditorState::new();
    /// let mut engine = Core::new();
    ///
    /// // UI widgets enqueue operations during rendering
    /// editor_state.command_queue_mut().enqueue(
    ///     EditorCommand::CreateEntity("Player".to_string())
    /// );
    /// editor_state.command_queue_mut().enqueue(
    ///     EditorCommand::CreateEntity("Enemy".to_string())
    /// );
    ///
    /// // After UI rendering, execute commands
    /// let created_entities = editor_state.execute_commands(&mut engine);
    /// assert_eq!(created_entities.len(), 2);
    ///
    /// // Update editor state for next frame
    /// if let Some(first_entity) = created_entities.first() {
    ///     editor_state.select_entity(*first_entity);
    /// }
    /// ```
    pub fn execute_commands(&mut self, engine_core: &mut Core) -> Vec<Entity> {
        self.command_queue.execute_all(engine_core)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_state_default_values() {
        let editor_state = EditorState::default();
        assert_eq!(editor_state.selected_entity(), None);
        assert_eq!(editor_state.assets().len(), 0);
        assert_eq!(editor_state.camera_position(), glam::Vec3::new(0.0, 0.0, 5.0));
        assert!(!editor_state.is_playing());
        assert!(editor_state.command_queue().is_empty());
    }

    #[test]
    fn entity_selection() {
        let mut editor_state = EditorState::new();
        let entity = Entity::from_raw(42);
        
        // Test selection
        editor_state.select_entity(entity);
        assert_eq!(editor_state.selected_entity(), Some(entity));
        
        // Test clearing selection
        editor_state.clear_selection();
        assert_eq!(editor_state.selected_entity(), None);
    }

    #[test]
    fn asset_management() {
        let mut editor_state = EditorState::new();
        
        // Add asset
        editor_state.add_asset("test.png".to_string(), "assets/test.png".to_string());
        assert_eq!(editor_state.get_asset_path("test.png"), Some(&"assets/test.png".to_string()));
        assert_eq!(editor_state.assets().len(), 1);
        
        // Remove asset
        let removed = editor_state.remove_asset("test.png");
        assert_eq!(removed, Some("assets/test.png".to_string()));
        assert_eq!(editor_state.get_asset_path("test.png"), None);
        assert_eq!(editor_state.assets().len(), 0);
    }

    #[test]
    fn camera_position_control() {
        let mut editor_state = EditorState::new();
        let new_pos = glam::Vec3::new(1.0, 2.0, 3.0);
        
        editor_state.set_camera_position(new_pos);
        assert_eq!(editor_state.camera_position(), new_pos);
    }

    #[test]
    fn play_mode_control() {
        let mut editor_state = EditorState::new();
        
        // Test toggling
        assert!(!editor_state.is_playing());
        editor_state.toggle_play_mode();
        assert!(editor_state.is_playing());
        editor_state.toggle_play_mode();
        assert!(!editor_state.is_playing());
        
        // Test explicit setting
        editor_state.set_play_mode(true);
        assert!(editor_state.is_playing());
        editor_state.set_play_mode(false);
        assert!(!editor_state.is_playing());
    }

    #[test]
    fn asset_scanning() {
        let mut editor_state = EditorState::new();
        editor_state.scan_assets_directory("test_assets");
        
        // Verify example assets were added
        assert!(editor_state.assets().len() > 0);
        assert!(editor_state.get_asset_path("example_texture.png").is_some());
    }

        #[test]
    fn command_queue_integration() {
        let mut editor_state = EditorState::new();
        let mut engine = Core::new();
        
        // Enqueue commands through editor state
        editor_state.command_queue_mut().enqueue(
            crate::editor_commands::EditorCommand::CreateEntity("Player".to_string())
        );
        editor_state.command_queue_mut().enqueue(
            crate::editor_commands::EditorCommand::CreateEntity("Enemy".to_string())
        );
        
        // Verify commands are queued
        assert_eq!(editor_state.command_queue().len(), 2);
        
        // Execute commands
        let created_entities = editor_state.execute_commands(&mut engine);
        
        // Verify results
        assert_eq!(created_entities.len(), 2);
        assert_eq!(editor_state.command_queue().len(), 0); // Queue should be empty
        
        // Verify entities exist in engine
        for entity in &created_entities {
            assert!(engine.world().get_entity(*entity).is_ok());
        }
        
        // Auto-select first created entity
        if let Some(first_entity) = created_entities.first() {
            editor_state.select_entity(*first_entity);
            assert_eq!(editor_state.selected_entity(), Some(*first_entity));
        }
    }

    #[test]
    fn command_queue_error_handling() {
        let mut editor_state = EditorState::new();
        let mut engine = Core::new();
        
        // Try to delete non-existent entity
        let fake_entity = Entity::from_raw(999);
        editor_state.command_queue_mut().enqueue(
            crate::editor_commands::EditorCommand::DeleteEntity(fake_entity)
        );
        
        // Execute command
        let created_entities = editor_state.execute_commands(&mut engine);
        
        // No entities should be created
        assert_eq!(created_entities.len(), 0);
        
        // Check that error result is recorded
        let results = editor_state.command_queue().last_results();
        assert_eq!(results.len(), 1);
        match &results[0] {
            crate::editor_commands::CommandResult::Error { message } => {
                assert!(message.contains("not found"));
            }
            _ => panic!("Expected error result"),
        }
    }
}
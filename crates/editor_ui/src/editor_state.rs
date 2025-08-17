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
///
/// # Example: Basic editor state usage
/// ```
/// use editor_ui::editor_state::EditorState;
/// use bevy_ecs::entity::Entity;
///
/// let mut editor_state = EditorState::default();
///
/// // Simulate entity selection
/// let entity = Entity::from_raw(42); // In real use, get from ECS World
/// editor_state.select_entity(entity);
/// assert_eq!(editor_state.selected_entity(), Some(entity));
///
/// // Add assets for browser
/// editor_state.add_asset("player.png".to_string(), "assets/player.png".to_string());
/// assert!(editor_state.get_asset_path("player.png").is_some());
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
}

impl Default for EditorState {
    fn default() -> Self {
        Self {
            selected_entity: None,
            assets: HashMap::new(),
            camera_position: glam::Vec3::new(0.0, 0.0, 5.0),
            is_playing: false,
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
    /// allowing the inspector to query and modify its components.
    ///
    /// # Arguments
    /// * `entity` - The entity to select for editing
    ///
    /// # Example: Entity selection workflow
    /// ```
    /// use editor_ui::editor_state::EditorState;
    /// use bevy_ecs::entity::Entity;
    ///
    /// let mut editor_state = EditorState::new();
    /// let entity = Entity::from_raw(42);
    ///
    /// editor_state.select_entity(entity);
    /// assert_eq!(editor_state.selected_entity(), Some(entity));
    /// ```
    pub fn select_entity(&mut self, entity: Entity) {
        self.selected_entity = Some(entity);
    }

    /// Clears the entity selection.
    ///
    /// # Why this system exists
    /// Editor needs to be able to deselect entities when clicking
    /// on empty space or when the selected entity is deleted.
    pub fn clear_selection(&mut self) {
        self.selected_entity = None;
    }

    /// Gets read-only access to the asset registry.
    ///
    /// # Why this system exists
    /// Asset browser and other UI panels need to display available
    /// assets without being able to modify the registry directly.
    pub fn assets(&self) -> &HashMap<String, String> {
        &self.assets
    }

    /// Adds an asset to the editor's asset registry.
    ///
    /// # Why this system exists
    /// Asset browser needs to display available assets for
    /// loading into the scene or assigning to entities.
    ///
    /// # Arguments
    /// * `name` - Display name for the asset browser
    /// * `path` - File path for loading the asset
    ///
    /// # Example: Asset registration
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
    pub fn camera_position(&self) -> glam::Vec3 {
        self.camera_position
    }

    /// Sets the editor camera position for viewport rendering.
    ///
    /// # Why this system exists
    /// Editor viewport needs independent camera control
    /// separate from any game cameras in the scene.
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
    pub fn is_playing(&self) -> bool {
        self.is_playing
    }

    /// Toggles between edit and play mode.
    ///
    /// # Why this system exists
    /// Editor needs to switch between editing (where entities can be
    /// modified) and play mode (where game systems run normally).
    ///
    /// # Example: Play mode control
    /// ```
    /// use editor_ui::editor_state::EditorState;
    ///
    /// let mut editor_state = EditorState::new();
    /// assert!(!editor_state.is_playing());
    ///
    /// editor_state.toggle_play_mode();
    /// assert!(editor_state.is_playing());
    ///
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
    /// # Arguments
    /// * `asset_dir` - Base directory to scan for assets
    ///
    /// # Example: Asset scanning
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
        // TODO: Implement directory scanning
        // For now, add some example assets for testing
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
}
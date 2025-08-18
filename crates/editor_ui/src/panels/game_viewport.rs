//! Game viewport panel for simulation controls in Nightshift editor.
//!
//! # How UI widgets connect to engine state
//! This panel demonstrates simulation control patterns:
//! - Play/pause controls that modify editor_state.is_playing
//! - Editor camera position display and controls
//! - Game state visualization and status information
//! - Future integration with renderer output texture display

use crate::EditorState;
use engine_core::app::Core;

/// Game viewport panel for simulation controls and game preview.
///
/// # How it connects to engine state
/// Provides game simulation control and preview interface:
/// - **Play/Pause Controls**: Toggle editor_state.is_playing for simulation state
/// - **Editor Camera Display**: Shows current camera position and provides controls
/// - **Game State Visualization**: Displays entity counts and simulation status
/// - **Viewport Area**: Reserved space for future 3D scene rendering integration
/// - **Simulation Feedback**: Visual indicators for edit vs. play modes
///
/// # Plugin extensibility
/// The viewport can be extended with specialized game development tools:
/// - Gizmo overlays for entity manipulation and transformation
/// - Debug visualization toggles for physics, colliders, and AI pathfinding
/// - Performance profiling widgets for frame time and memory usage
/// - Recording and playback controls for gameplay testing sessions
///
/// # Example: Integration with renderer output
/// ```rust
/// // Future integration with 3D renderer
/// if let Some(game_texture) = app.renderer().get_viewport_texture() {
///     ui.image(game_texture, viewport_size);
/// } else {
///     // Placeholder viewport display
///     ui.painter().rect_filled(rect, 0.0, background_color);
/// }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct GameViewportPanel {
    /// Panel title displayed in the editor interface
    title: String,
    /// Whether to show simulation statistics and debug info
    show_stats: bool,
    /// Whether to show camera control widgets
    show_camera_controls: bool,
}

impl GameViewportPanel {
    /// Creates a new game viewport panel with default configuration.
    ///
    /// # Returns
    /// Panel configured for game simulation with "Game Viewport" title
    pub fn new() -> Self {
        Self {
            title: "Game Viewport".to_string(),
            show_stats: true,
            show_camera_controls: false,
        }
    }

    /// Creates a game viewport panel with custom title.
    ///
    /// # Arguments
    /// * `title` - Custom title for the panel header
    ///
    /// # Returns
    /// Panel configured with the specified title
    pub fn with_title(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            show_stats: true,
            show_camera_controls: false,
        }
    }

    /// Enables simulation statistics display.
    ///
    /// # Arguments
    /// * `show_stats` - Whether to show entity counts and performance info
    ///
    /// # Returns
    /// Self for method chaining
    pub fn with_stats(mut self, show_stats: bool) -> Self {
        self.show_stats = show_stats;
        self
    }

    /// Enables camera control widgets in the viewport.
    ///
    /// # Arguments
    /// * `show_camera_controls` - Whether to show camera manipulation controls
    ///
    /// # Returns
    /// Self for method chaining
    pub fn with_camera_controls(mut self, show_camera_controls: bool) -> Self {
        self.show_camera_controls = show_camera_controls;
        self
    }
}

impl Default for GameViewportPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::gui::EditorPanel for GameViewportPanel {
    fn name(&self) -> &str {
        &self.title
    }

    /// Draws game simulation controls and viewport with engine state integration.
    ///
    /// # How UI widgets connect to engine state
    /// This method demonstrates comprehensive simulation control workflow:
    ///
    /// ## Play/Pause State Management
    /// ```rust
    /// // Play/pause controls modify simulation state
    /// if ui.button("▶ Play").clicked() {
    ///     editor_state.set_play_mode(true);
    ///     // Engine systems can check editor_state.is_playing() to enable/disable
    /// }
    ///
    /// // Stop button returns to edit mode
    /// if ui.button("⏹ Stop").clicked() {
    ///     editor_state.set_play_mode(false);
    ///     // Game systems pause, editing capabilities resume
    /// }
    /// ```
    ///
    /// ## Editor Camera Integration
    /// ```rust
    /// // Camera position display and control
    /// let camera_pos = editor_state.camera_position();
    /// ui.label(format!("Camera: ({:.1}, {:.1}, {:.1})", 
    ///     camera_pos.x, camera_pos.y, camera_pos.z));
    ///
    /// // Camera controls modify editor state
    /// if ui.button("Reset Camera").clicked() {
    ///     editor_state.set_camera_position(Vec3::ZERO);
    /// }
    /// ```
    ///
    /// ## Game State Visualization
    /// ```rust
    /// // Display current world state
    /// let entity_count = app.world().entities().len();
    /// ui.label(format!("Entities: {}", entity_count));
    ///
    /// // Show simulation mode
    /// let mode = if editor_state.is_playing() { "Playing" } else { "Editing" };
    /// ui.colored_label(mode_color, mode);
    /// ```
    ///
    /// # Arguments
    /// * `ui` - egui UI context for widget rendering and viewport display
    /// * `app` - Mutable Core app reference for world state queries
    /// * `editor_state` - Mutable editor state for simulation and camera control
    fn draw(&mut self, ui: &mut egui::Ui, app: &mut Core, editor_state: &mut EditorState) {
        ui.heading("🎮 Game Viewport");
        ui.separator();

        // Viewport control bar
        ui.horizontal(|ui| {
            // Play/pause simulation controls
            let play_text = if editor_state.is_playing() { "⏸ Pause" } else { "▶ Play" };
            let play_color = if editor_state.is_playing() { 
                egui::Color32::from_rgb(255, 165, 0) // Orange for pause
            } else { 
                egui::Color32::from_rgb(100, 255, 100) // Green for play
            };
            
            if ui.button(egui::RichText::new(play_text).color(play_color)).clicked() {
                editor_state.toggle_play_mode();
                let mode = if editor_state.is_playing() { "Playing" } else { "Paused" };
                println!("🎮 Game mode changed to: {}", mode);
            }
            
            if ui.button("⏹ Stop").clicked() {
                editor_state.set_play_mode(false);
                println!("⏹ Game stopped - returning to edit mode");
            }
            
            ui.separator();
            
            // Viewport options
            ui.checkbox(&mut self.show_stats, "Stats");
            ui.checkbox(&mut self.show_camera_controls, "Camera");
            
            if ui.button("🔄 Reset").clicked() {
                editor_state.set_play_mode(false);
                editor_state.set_camera_position(glam::Vec3::new(0.0, 0.0, 5.0));
                println!("🔄 Viewport reset to default state");
            }
        });

        // Stats display bar
        if self.show_stats {
            ui.horizontal(|ui| {
                // Entity count from ECS World
                let entity_count = app.world().entities().len();
                ui.label(format!("Entities: {}", entity_count));
                
                ui.separator();
                
                // Simulation mode indicator
                let mode_text = if editor_state.is_playing() { "🎮 PLAY MODE" } else { "✏️ EDIT MODE" };
                let mode_color = if editor_state.is_playing() {
                    egui::Color32::from_rgb(100, 255, 100) // Green for play
                } else {
                    egui::Color32::from_rgb(100, 150, 255) // Blue for edit
                };
                ui.colored_label(mode_color, mode_text);
                
                ui.separator();
                
                // Camera position info
                let cam_pos = editor_state.camera_position();
                ui.small(format!("Camera: ({:.1}, {:.1}, {:.1})", cam_pos.x, cam_pos.y, cam_pos.z));
                
                ui.separator();
                
                // Command queue status
                let pending_commands = editor_state.command_queue().len();
                if pending_commands > 0 {
                    ui.colored_label(
                        egui::Color32::YELLOW,
                        format!("⏳ Commands: {}", pending_commands)
                    );
                }
            });
        }

        // Camera controls (if enabled)
        if self.show_camera_controls {
            ui.horizontal(|ui| {
                ui.label("Camera Controls:");
                
                if ui.button("🎯 Focus Origin").clicked() {
                    editor_state.set_camera_position(glam::Vec3::new(0.0, 0.0, 5.0));
                    println!("🎯 Editor camera focused on world origin");
                }
                
                if ui.button("⬆️ Move Up").clicked() {
                    let mut pos = editor_state.camera_position();
                    pos.y += 1.0;
                    editor_state.set_camera_position(pos);
                }
                
                if ui.button("⬇️ Move Down").clicked() {
                    let mut pos = editor_state.camera_position();
                    pos.y -= 1.0;
                    editor_state.set_camera_position(pos);
                }
                
                if ui.button("↩️ Move Back").clicked() {
                    let mut pos = editor_state.camera_position();
                    pos.z += 1.0;
                    editor_state.set_camera_position(pos);
                }
                
                if ui.button("↪️ Move Forward").clicked() {
                    let mut pos = editor_state.camera_position();
                    pos.z -= 1.0;
                    editor_state.set_camera_position(pos);
                }
            });
        }

        ui.separator();

        // Main viewport area
        let available_size = ui.available_size();
        let (_, rect) = ui.allocate_space(available_size);
        
        // Viewport background color based on simulation mode
        let bg_color = if editor_state.is_playing() {
            egui::Color32::from_rgb(40, 60, 40) // Green tint for play mode
        } else {
            egui::Color32::from_rgb(40, 40, 60) // Blue tint for edit mode
        };
        
        // Draw viewport background
        ui.painter().rect_filled(rect, 5.0, bg_color);
        
        // Draw viewport border with mode-appropriate color
        let border_color = if editor_state.is_playing() {
            egui::Color32::from_rgb(100, 255, 100) // Green border for play
        } else {
            egui::Color32::from_rgb(100, 150, 255) // Blue border for edit
        };
        ui.painter().rect_stroke(rect, 5.0, egui::Stroke::new(2.0, border_color), egui::StrokeKind::Middle);
        
        // Centered status and information display
        ui.allocate_ui_at_rect(rect, |ui| {
            ui.centered_and_justified(|ui| {
                let entity_count = app.world().entities().len();
                let mode_text = if editor_state.is_playing() { "🎮 PLAY MODE" } else { "✏️ EDIT MODE" };
                
                let info_text = format!(
                    "{}\n\n📊 Entities: {}\n🎯 Selected: {:?}\n📹 Camera: {:.1?}\n⏱️ Commands: {}",
                    mode_text,
                    entity_count,
                    editor_state.selected_entity(),
                    editor_state.camera_position(),
                    editor_state.command_queue().len()
                );
                
                ui.colored_label(egui::Color32::WHITE, info_text);
                
                ui.separator();
                
                // Placeholder for future 3D rendering integration
                ui.small("3D Scene Rendering");
                ui.small("(Will be integrated with wgpu renderer)");
                
                // TODO: Future integration with renderer output
                // if let Some(game_texture) = app.renderer().get_viewport_texture() {
                //     ui.image(game_texture, available_size);
                // }
            });
        });
        
        // Viewport interaction handling (for future mouse/keyboard input)
        let response = ui.interact(rect, ui.id(), egui::Sense::click());
        if response.clicked() {
            println!("🖱️ Viewport clicked - future camera/selection handling");
            // TODO: Implement viewport click handling for entity selection
            // TODO: Implement camera orbit/pan controls with mouse drag
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::EditorPanel;

    #[test]
    fn game_viewport_panel_creation() {
        let panel = GameViewportPanel::new();
        assert_eq!(panel.name(), "Game Viewport");
        assert!(panel.show_stats);
        assert!(!panel.show_camera_controls);
    }

    #[test]
    fn game_viewport_panel_custom_title() {
        let panel = GameViewportPanel::with_title("Custom Viewport");
        assert_eq!(panel.name(), "Custom Viewport");
    }

    #[test]
    fn game_viewport_panel_with_options() {
        let panel = GameViewportPanel::new()
            .with_stats(false)
            .with_camera_controls(true);
        assert!(!panel.show_stats);
        assert!(panel.show_camera_controls);
    }

    #[test]
    fn game_viewport_panel_implements_traits() {
        let panel = GameViewportPanel::new();
        
        // Test Debug trait
        let debug_str = format!("{:?}", panel);
        assert!(debug_str.contains("GameViewportPanel"));
        
        // Test Clone trait
        let cloned = panel.clone();
        assert_eq!(panel, cloned);
    }
}
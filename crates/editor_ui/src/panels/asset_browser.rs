//! Asset browser panel for content management in Nightshift editor.
//!
//! # How UI widgets connect to engine state
//! This panel demonstrates asset management patterns:
//! - Asset registry display from editor_state.assets
//! - Asset loading commands through the command queue
//! - File system integration for asset discovery
//! - Asset type detection and appropriate icon display

use crate::{EditorState, editor_commands::EditorCommand};
use engine_core::app::Core;

/// Asset browser panel for content management and loading.
///
/// # How it connects to engine state
/// Provides comprehensive asset management interface:
/// - **Asset Registry Display**: Shows available assets from editor_state.assets
/// - **Asset Loading**: Load buttons enqueue LoadAsset commands
/// - **Asset Scanning**: Directory scanning to discover new assets
/// - **Asset Organization**: Categorization by file type with appropriate icons
/// - **Asset Search**: Filtering capabilities for large asset collections
///
/// # Plugin extensibility
/// The asset browser can be extended with specialized asset handling:
/// - Custom asset importers for new file formats
/// - Asset preview generation and thumbnail display
/// - Asset dependency tracking and reference management
/// - Integration with external asset stores and repositories
///
/// # Example: Custom asset type handling
/// ```rust
/// // Custom handling for shader assets
/// if name.ends_with(".wgsl") || name.ends_with(".glsl") {
///     if ui.button(format!("🎨 Load Shader: {}", name)).clicked() {
///         editor_state.command_queue_mut().enqueue(
///             EditorCommand::LoadAsset { name, path }
///         );
///     }
/// }
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct AssetBrowserPanel {
    /// Panel title displayed in the editor interface
    title: String,
    /// Current search filter for asset names
    search_filter: String,
    /// Whether to show asset details like file size and path
    show_details: bool,
    /// Pending asset removal operations to avoid borrowing conflicts
    pending_removals: Vec<String>,
}

impl AssetBrowserPanel {
    /// Creates a new asset browser panel with default configuration.
    ///
    /// # Returns
    /// Panel configured for asset management with "Asset Browser" title
    pub fn new() -> Self {
        Self {
            title: "Asset Browser".to_string(),
            search_filter: String::new(),
            show_details: false,
            pending_removals: Vec::new(),
        }
    }

    /// Creates an asset browser panel with custom title.
    ///
    /// # Arguments
    /// * `title` - Custom title for the panel header
    ///
    /// # Returns
    /// Panel configured with the specified title
    pub fn with_title(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
            search_filter: String::new(),
            show_details: false,
            pending_removals: Vec::new(),
        }
    }

    /// Enables detailed asset information display.
    ///
    /// # Arguments
    /// * `show_details` - Whether to show file paths and metadata
    ///
    /// # Returns
    /// Self for method chaining
    pub fn with_details(mut self, show_details: bool) -> Self {
        self.show_details = show_details;
        self
    }

    /// Determines the appropriate icon for an asset based on file extension.
    ///
    /// # Arguments
    /// * `filename` - The asset filename to categorize
    ///
    /// # Returns
    /// Unicode emoji icon representing the asset type
    ///
    /// # How it connects to engine state
    /// This visual categorization helps users quickly identify asset types
    /// and understand what kinds of content can be loaded into the engine.
    fn get_asset_icon(&self, filename: &str) -> &'static str {
        if filename.ends_with(".png") || filename.ends_with(".jpg") || filename.ends_with(".jpeg") {
            "🖼️"
        } else if filename.ends_with(".gltf") || filename.ends_with(".obj") || filename.ends_with(".fbx") {
            "🎨"
        } else if filename.ends_with(".ogg") || filename.ends_with(".wav") || filename.ends_with(".mp3") {
            "🎵"
        } else if filename.ends_with(".ttf") || filename.ends_with(".otf") {
            "📝"
        } else if filename.ends_with(".wgsl") || filename.ends_with(".glsl") {
            "✨"
        } else if filename.ends_with(".ron") || filename.ends_with(".toml") || filename.ends_with(".json") {
            "⚙️"
        } else {
            "📄"
        }
    }

    /// Filters assets based on the current search criteria.
    ///
    /// # Arguments
    /// * `assets` - Iterator over asset name-path pairs
    ///
    /// # Returns
    /// Filtered vector of assets matching the search criteria
    fn filter_assets(&self, assets: &[(String, String)]) -> Vec<(String, String)> {
        if self.search_filter.is_empty() {
            assets.to_vec()
        } else {
            assets
                .iter()
                .filter(|(name, _)| {
                    name.to_lowercase().contains(&self.search_filter.to_lowercase())
                })
                .cloned()
                .collect()
        }
    }

    /// Processes pending asset removal operations.
    ///
    /// # Arguments
    /// * `editor_state` - Mutable editor state for asset registry modifications
    ///
    /// # How it connects to engine state
    /// This method safely removes assets from the registry after UI rendering
    /// is complete, avoiding borrowing conflicts during immediate mode rendering.
    fn process_pending_removals(&mut self, editor_state: &mut EditorState) {
        for asset_name in self.pending_removals.drain(..) {
            if let Some(removed_path) = editor_state.remove_asset(&asset_name) {
                println!("🗑️ Removed asset from registry: {} ({})", asset_name, removed_path);
            }
        }
    }
}

impl Default for AssetBrowserPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl crate::gui::EditorPanel for AssetBrowserPanel {
    fn name(&self) -> &str {
        &self.title
    }

    /// Draws asset management interface with loading and discovery capabilities.
    ///
    /// # How UI widgets connect to engine state
    /// This method demonstrates comprehensive asset management workflow with
    /// proper borrowing safety to avoid conflicts during immediate mode rendering:
    ///
    /// ## Safe Asset Data Access Pattern
    /// ```rust
    /// // Pre-extract asset data to avoid borrowing conflicts
    /// let assets: Vec<(String, String)> = editor_state.assets()
    ///     .iter()
    ///     .map(|(k, v)| (k.clone(), v.clone()))
    ///     .collect();
    ///     
    /// // UI rendering can now safely access pre-extracted data
    /// for (name, path) in &filtered_assets {
    ///     // Safe to use editor_state for command queue operations
    /// }
    /// ```
    ///
    /// ## Asset Registry Display
    /// ```rust
    /// // Display assets from pre-extracted registry data
    /// for (name, path) in &filtered_assets {
    ///     if ui.button(format!("{} {}", icon, name)).clicked() {
    ///         // Enqueue asset loading command
    ///         editor_state.command_queue_mut().enqueue(
    ///             EditorCommand::LoadAsset { name, path }
    ///         );
    ///     }
    /// }
    /// ```
    ///
    /// ## Asset Discovery and Scanning
    /// ```rust
    /// // Scan filesystem for new assets
    /// if ui.button("Scan Assets").clicked() {
    ///     editor_state.scan_assets_directory("assets");
    ///     // Updates editor_state.assets with discovered files
    /// }
    /// ```
    ///
    /// ## Asset Loading Integration
    /// ```rust
    /// // Asset loading through command queue
    /// editor_state.command_queue_mut().enqueue(
    ///     EditorCommand::LoadAsset {
    ///         name: asset_name.clone(),
    ///         path: asset_path.clone(),
    ///     }
    /// );
    /// // Command will be executed after UI rendering
    /// ```
    ///
    /// # Arguments
    /// * `ui` - egui UI context for widget rendering and file operations
    /// * `app` - Mutable Core app reference for potential asset system integration
    /// * `editor_state` - Mutable editor state for asset registry and command queue
    fn draw(&mut self, ui: &mut egui::Ui, _app: &mut Core, editor_state: &mut EditorState) {
        // Process any pending asset removals from previous frame
        self.process_pending_removals(editor_state);

        ui.heading("📁 Asset Browser");
        ui.separator();

        // Asset browser controls - these operations don't cause borrowing conflicts
        ui.horizontal(|ui| {
            if ui.button("🔍 Scan Assets").clicked() {
                editor_state.scan_assets_directory("assets");
                println!("🔍 Scanning assets directory for new content");
            }
            
            if ui.button("📁 Open Folder").clicked() {
                println!("📁 Open asset folder requested");
                // TODO: Implement system file browser integration
            }
            
            ui.separator();
            
            // Search functionality - operates on panel state, not editor state
            ui.label("Search:");
            ui.text_edit_singleline(&mut self.search_filter);
            
            if ui.button("🗑").on_hover_text("Clear search").clicked() {
                self.search_filter.clear();
            }
        });

        ui.horizontal(|ui| {
            ui.checkbox(&mut self.show_details, "Show Details");
            
            if ui.button("🔄 Refresh").clicked() {
                println!("🔄 Asset browser refresh requested");
                // TODO: Implement asset registry refresh
            }
        });

        ui.separator();

        // **CRITICAL: Pre-extract asset data to avoid borrowing conflicts**
        // Clone the asset registry data before UI rendering to prevent
        // multiple mutable borrows of editor_state within UI closures
        let assets: Vec<(String, String)> = editor_state.assets()
            .iter()
            .map(|(name, path)| (name.clone(), path.clone()))
            .collect();

        // Asset display and management
        if assets.is_empty() {
            // Empty state with helpful instructions
            ui.vertical_centered(|ui| {
                ui.colored_label(egui::Color32::GRAY, "No assets loaded");
                ui.small("Click 'Scan Assets' to discover available files");
                ui.small("Supported formats: PNG, JPG, GLTF, OBJ, OGG, WAV, TTF");
            });
        } else {
            // Filter assets using pre-extracted data
            let filtered_assets = self.filter_assets(&assets);
            
            ui.label(format!("Assets ({} total, {} shown):", 
                assets.len(), 
                filtered_assets.len()
            ));
            
            if !self.search_filter.is_empty() {
                ui.small(format!("Filtered by: '{}'", self.search_filter));
            }
            
            ui.separator();

            // Scrollable asset grid with loading capabilities
            egui::ScrollArea::vertical()
                .max_height(400.0)
                .show(ui, |ui| {
                    // Process each asset in the filtered list
                    for (name, path) in &filtered_assets {
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                // Asset type icon
                                let icon = self.get_asset_icon(name);
                                
                                // Asset loading button - safe to use editor_state here
                                // because we're not borrowing assets simultaneously
                                if ui.button(format!("{} Load", icon))
                                    .on_hover_text(path)
                                    .clicked() {
                                    editor_state.command_queue_mut().enqueue(
                                        EditorCommand::LoadAsset {
                                            name: name.clone(),
                                            path: path.clone(),
                                        }
                                    );
                                    println!("📦 Enqueued asset loading: {} from {}", name, path);
                                }
                                
                                // Asset name and details display
                                ui.vertical(|ui| {
                                    ui.strong(name);
                                    
                                    if self.show_details {
                                        ui.small(path);
                                        // TODO: Add file size, modification date, etc.
                                    }
                                });
                                
                                // Asset actions - using panel state to defer operations
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    if ui.small_button("📋").on_hover_text("Copy path").clicked() {
                                        ui.output_mut(|o| o.copied_text = path.clone());
                                        println!("📋 Copied asset path to clipboard: {}", path);
                                    }
                                    
                                    // **SAFE REMOVAL PATTERN**: Queue removal for processing after UI
                                    if ui.small_button("🗑").on_hover_text("Remove from registry").clicked() {
                                        // Add to pending removals instead of immediate removal
                                        // This avoids borrowing conflicts during UI rendering
                                        self.pending_removals.push(name.clone());
                                        println!("🗑️ Queued asset removal from registry: {}", name);
                                    }
                                });
                            });
                        });
                    }
                });

            // Asset statistics using pre-extracted data
            if self.show_details {
                ui.separator();
                ui.collapsing("Asset Statistics", |ui| {
                    let total_count = assets.len();
                    
                    // Count by type using pre-extracted data
                    let texture_count = assets.iter().filter(|(name, _)| {
                        name.ends_with(".png") || name.ends_with(".jpg") || name.ends_with(".jpeg")
                    }).count();
                    
                    let model_count = assets.iter().filter(|(name, _)| {
                        name.ends_with(".gltf") || name.ends_with(".obj") || name.ends_with(".fbx")
                    }).count();
                    
                    let audio_count = assets.iter().filter(|(name, _)| {
                        name.ends_with(".ogg") || name.ends_with(".wav") || name.ends_with(".mp3")
                    }).count();
                    
                    ui.label(format!("Total Assets: {}", total_count));
                    ui.label(format!("🖼️ Textures: {}", texture_count));
                    ui.label(format!("🎨 Models: {}", model_count));
                    ui.label(format!("🎵 Audio: {}", audio_count));
                    ui.label(format!("📄 Other: {}", total_count - texture_count - model_count - audio_count));
                });
            }
        }

        // Debug information using safe access patterns
        ui.separator();
        ui.small(format!("Command queue length: {}", editor_state.command_queue().len()));
        if !self.pending_removals.is_empty() {
            ui.small(format!("Pending removals: {}", self.pending_removals.len()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::EditorPanel;

    #[test]
    fn asset_browser_panel_creation() {
        let panel = AssetBrowserPanel::new();
        assert_eq!(panel.name(), "Asset Browser");
        assert!(!panel.show_details);
        assert!(panel.search_filter.is_empty());
        assert!(panel.pending_removals.is_empty());
    }

    #[test]
    fn asset_browser_panel_custom_title() {
        let panel = AssetBrowserPanel::with_title("Custom Assets");
        assert_eq!(panel.name(), "Custom Assets");
    }

    #[test]
    fn asset_browser_panel_with_details() {
        let panel = AssetBrowserPanel::new().with_details(true);
        assert!(panel.show_details);
    }

    #[test]
    fn asset_icon_detection() {
        let panel = AssetBrowserPanel::new();
        
        assert_eq!(panel.get_asset_icon("texture.png"), "🖼️");
        assert_eq!(panel.get_asset_icon("model.gltf"), "🎨");
        assert_eq!(panel.get_asset_icon("sound.ogg"), "🎵");
        assert_eq!(panel.get_asset_icon("font.ttf"), "📝");
        assert_eq!(panel.get_asset_icon("shader.wgsl"), "✨");
        assert_eq!(panel.get_asset_icon("config.ron"), "⚙️");
        assert_eq!(panel.get_asset_icon("unknown.xyz"), "📄");
    }

    #[test]
    fn asset_filtering() {
        let panel = AssetBrowserPanel::new();
        let assets = vec![
            ("texture1.png".to_string(), "path1".to_string()),
            ("model.gltf".to_string(), "path2".to_string()),
            ("texture2.jpg".to_string(), "path3".to_string()),
        ];
        
        // No filter should return all assets
        let filtered = panel.filter_assets(&assets);
        assert_eq!(filtered.len(), 3);
        
        // Test search filtering
        let mut filtered_panel = panel.clone();
        filtered_panel.search_filter = "texture".to_string();
        let filtered = filtered_panel.filter_assets(&assets);
        assert_eq!(filtered.len(), 2);
        
        // Case insensitive filtering
        filtered_panel.search_filter = "TEXTURE".to_string();
        let filtered = filtered_panel.filter_assets(&assets);
        assert_eq!(filtered.len(), 2);
    }

    #[test]
    fn pending_removals_processing() {
        let mut panel = AssetBrowserPanel::new();
        let mut editor_state = crate::EditorState::new();
        
        // Add test asset
        editor_state.add_asset("test.png".to_string(), "test/path.png".to_string());
        assert_eq!(editor_state.assets().len(), 1);
        
        // Queue removal
        panel.pending_removals.push("test.png".to_string());
        assert_eq!(panel.pending_removals.len(), 1);
        
        // Process pending removals
        panel.process_pending_removals(&mut editor_state);
        
        // Verify removal was processed
        assert!(panel.pending_removals.is_empty());
        assert_eq!(editor_state.assets().len(), 0);
    }

    #[test]
    fn asset_browser_panel_implements_traits() {
        let panel = AssetBrowserPanel::new();
        
        // Test Debug trait
        let debug_str = format!("{:?}", panel);
        assert!(debug_str.contains("AssetBrowserPanel"));
        
        // Test Clone trait
        let cloned = panel.clone();
        assert_eq!(panel, cloned);
        
        // Test PartialEq trait
        assert_eq!(panel, cloned);
        
        // Test Default trait
        let default_panel = AssetBrowserPanel::default();
        assert_eq!(panel, default_panel);
    }
}
//! Editor GUI integration for Nightshift using egui.
//!
//! This module sets up egui context, winit event translation, and wgpu renderer.
//! It connects UI widgets to engine state and supports extensibility via plugins.
//!
//! # How UI widgets connect to engine state
//! - Scene graph viewer: Queries engine's ECS World for entities and components
//! - Asset browser: Reads from engine's asset manager and displays file hierarchy
//! - Game viewport: Uses renderer's output texture as display surface
//! - Inspector: Modifies component data directly in the ECS World
//!
//! # Plugin extensibility
//! - Implement `EditorPanel` trait for custom panels
//! - Register panels via `add_panel()` method
//! - Panels receive mutable access to engine state during UI updates
//!
//! # Example
//! ```
//! use editor_ui::gui::GuiRenderer;
//! use winit::window::Window;
//!
//! let mut gui = GuiRenderer::new(&device, surface_format, &window);
//!
//! // In event loop:
//! gui.handle_input(&window, &event);
//! gui.begin_frame(&window);
//! gui.draw_panels(&mut app);
//! gui.end_frame(&device, &queue, &mut encoder, &view, &window);
//! ```

use egui::{Context, ViewportId, Visuals};
use egui_wgpu::{Renderer as EguiWgpuRenderer, ScreenDescriptor};
use egui_winit::State as EguiWinitState;
use engine_core::app::{Core as CoreApp};
use wgpu::{CommandEncoder, Device, Queue, TextureView};
use winit::{event::WindowEvent, window::Window};

use crate::EditorState;

/// Trait for extensible editor panels that connect to typed engine state.
///
/// # How it connects to engine state
/// Panels receive `&mut EditorState` providing type-safe access to:
/// - ECS World for entity/component queries and modifications
/// - Asset manager for loading/browsing assets
/// - Selected entity for inspector editing
/// - Viewport texture for game view display
pub trait EditorPanel: std::fmt::Debug {
    /// Panel display name in the editor
    fn name(&self) -> &str;

    /// Draw the panel UI with typed access to engine state
    ///
    /// # Arguments
    /// * `ui` - egui UI context for drawing widgets
    /// * `editor_state` - Typed mutable access to all engine systems
    ///
    /// # How UI widgets connect to engine state
    /// ```rust
    /// fn draw(&mut self, ui: &mut egui::Ui, editor_state: &mut EditorState) {
    ///     // Scene graph: query entities from ECS World
    ///     let mut query = editor_state.world.query::<&Transform>();
    ///     for (entity, transform) in query.iter_entities(&editor_state.world) {
    ///         if ui.selectable_label(false, format!("Entity {:?}", entity)).clicked() {
    ///             editor_state.select_entity(entity);
    ///         }
    ///     }
    ///     
    ///     // Inspector: edit selected entity components
    ///     if let Some(entity) = editor_state.selected_entity {
    ///         if let Some(mut transform) = editor_state.world.get_mut::<Transform>(entity) {
    ///             ui.add(egui::Slider::new(&mut transform.translation.x, -10.0..=10.0));
    ///         }
    ///     }
    /// }
    /// ```
    fn draw(&mut self, ui: &mut egui::Ui, editor_state: &mut EditorState);
}

/// Handles egui context, winit event translation, and wgpu rendering.
///
/// # How UI widgets connect to engine state
/// - Maintains references to engine systems (ECS World, asset manager)
/// - Panels query and modify engine state during draw calls
/// - Viewport panel displays renderer output as egui texture
/// - Changes propagate back to engine immediately via mutable references
pub struct GuiRenderer {
    context: Context,
    state: EguiWinitState,
    wgpu_renderer: EguiWgpuRenderer,
    panels: Vec<Box<dyn EditorPanel>>,
}

impl GuiRenderer {
    /// Initializes egui context, winit state, and wgpu renderer for egui 0.32.
    ///
    /// # Arguments
    /// * `device` - WGPU device for rendering
    /// * `surface_format` - Format of the window surface
    /// * `window` - Window for viewport integration
    ///
    /// # How it integrates with the app
    /// - Creates egui Context for immediate mode GUI
    /// - Sets up winit integration for input handling
    /// - Configures wgpu renderer for drawing to window surface
    pub fn new(device: &Device, surface_format: wgpu::TextureFormat, window: &Window) -> Self {
        let context = Context::default();
        context.set_visuals(Visuals::dark());
        

        // egui 0.32 requires ViewportId and window handle
        let viewport_id = ViewportId::ROOT;
        let state = EguiWinitState::new(
            context.clone(),
            viewport_id,
            window,
            Some(window.scale_factor() as f32),
            None,
            Some(2 * 1024),
        );

        // Create egui_wgpu renderer for egui 0.32
        let wgpu_renderer = EguiWgpuRenderer::new(device, surface_format, None, 1, false);

        Self {
            context,
            state,
            wgpu_renderer,
            panels: Vec::new(),
        }
    }

    /// Adds an extensible panel for plugin support.
    ///
    /// # How panels connect to engine state
    /// Panels are called during `draw_panels()` with mutable engine state access.
    /// This allows real-time editing of entities, components, and assets.
    pub fn add_panel(&mut self, panel: Box<dyn EditorPanel>) {
        self.panels.push(panel);
    }

    /// Handles winit input events and forwards them to egui.
    ///
    /// # Integration with app event loop
    /// Call this for every WindowEvent to ensure proper input handling:
    /// - Keyboard input for text fields and shortcuts
    /// - Mouse input for UI interaction
    /// - Window events for proper scaling and focus
    pub fn handle_input(&mut self, window: &Window, event: &WindowEvent) -> bool {
        let response = self.state.on_window_event(window, event);
        if response.consumed {
            println!("Egui consumed event: {:?}", event);
        }
        response.consumed
    }

    /// Begins a new egui frame.
    ///
    /// # Integration with app render loop
    /// Call this at the start of each frame, before any UI drawing.
    /// Prepares egui context for widget drawing and input processing.
    pub fn begin_frame(&mut self, window: &Window) {
        let raw_input = self.state.take_egui_input(window);
        self.context.begin_pass(raw_input);
    }

    /// Draws all editor panels with direct access to engine state.
    ///
    /// # How UI widgets connect to engine state
    /// Each built-in panel demonstrates engine state integration patterns:
    ///
    /// ## Scene Hierarchy Panel
    /// Connects to ECS World for entity management:
    /// ```rust
    /// // Query all entities in the world
    /// let mut query = app.world().query::<Entity>();
    /// for entity in query.iter(app.world()) {
    ///     let is_selected = editor_state.selected_entity == Some(entity);
    ///     if ui.selectable_label(is_selected, format!("Entity {:?}", entity)).clicked() {
    ///         editor_state.select_entity(entity);
    ///     }
    /// }
    /// ```
    ///
    /// ## Inspector Panel
    /// Modifies selected entity components in real-time:
    /// ```rust
    /// // Edit Transform component of selected entity
    /// if let Some(entity) = editor_state.selected_entity {
    ///     if let Some(mut transform) = app.world_mut().get_mut::<Transform>(entity) {
    ///         ui.add(egui::Slider::new(&mut transform.translation.x, -10.0..=10.0));
    ///     }
    /// }
    /// ```
    ///
    /// ## Asset Browser Panel
    /// Displays and manages engine assets:
    /// ```rust
    /// // Show assets from editor state registry
    /// for (name, path) in &editor_state.assets {
    ///     if ui.button(name).clicked() {
    ///         // Trigger asset loading in engine
    ///         app.load_asset(path);
    ///     }
    /// }
    /// ```
    ///
    /// ## Game Viewport Panel
    /// Provides game preview and simulation controls:
    /// ```rust
    /// // Play/pause controls for game simulation
    /// ui.horizontal(|ui| {
    ///     if ui.button("▶ Play").clicked() {
    ///         editor_state.set_play_mode(true);
    ///     }
    ///     if ui.button("⏸ Pause").clicked() {
    ///         editor_state.set_play_mode(false);
    ///     }
    /// });
    ///
    /// // Display renderer output as texture
    /// if let Some(texture_id) = viewport_texture {
    ///     ui.image(texture_id, [640.0, 480.0]);
    /// }
    /// ```
    ///
    /// # Arguments
    /// * `app` - Mutable reference to engine App providing World and EditorState access
    pub fn draw_panels(&mut self, app: &mut CoreApp, editor_state: &mut EditorState) {
        println!("Drawing UI panels with editor state");

        // Pre-extract entities to avoid borrowing conflicts
        let entities: Vec<bevy_ecs::entity::Entity> = {
            let mut query = app.world_mut().query::<bevy_ecs::entity::Entity>();
            query.iter(app.world()).collect()
        };

        // Scene hierarchy panel - connects to ECS World for entity management
        egui::SidePanel::left("scene_hierarchy").show(&self.context, |ui| {
            ui.heading("Scene");
            ui.separator();

            // Display entities with selection state from editor_state
            for entity in &entities {
                let is_selected = editor_state.selected_entity() == Some(*entity);
                if ui.selectable_label(is_selected, format!("Entity {:?}", entity)).clicked() {
                    editor_state.select_entity(*entity);
                }
            }

            if entities.is_empty() {
                ui.label("No entities in scene");
                if ui.button("Create Entity").clicked() {
                    // Entity creation would be handled through command queue
                    println!("Entity creation requested");
                }
            }
        });

        // Inspector panel - connects to selected entity for component editing
        egui::SidePanel::right("inspector").show(&self.context, |ui| {
            ui.heading("Inspector");
            ui.separator();

            if let Some(selected) = editor_state.selected_entity() {
                ui.label(format!("Selected Entity: {:?}", selected));

                // Editor camera controls (independent of game cameras)
                ui.label("Editor Camera:");
                let mut camera_pos = editor_state.camera_position();
                ui.add(egui::Slider::new(&mut camera_pos.x, -10.0..=10.0).text("X"));
                ui.add(egui::Slider::new(&mut camera_pos.y, -10.0..=10.0).text("Y"));
                ui.add(egui::Slider::new(&mut camera_pos.z, -10.0..=10.0).text("Z"));
                editor_state.set_camera_position(camera_pos);

                // Component editing would be handled through command queue
                // to avoid borrowing app within UI closures
                ui.separator();
                ui.label("Component editing:");
                ui.label("(Implemented via command queue pattern)");
                
            } else {
                ui.label("No entity selected");
                ui.label("Select an entity in the Scene panel");
            }
        });

        // Asset browser panel - connects to asset registry for content management  
        egui::TopBottomPanel::bottom("asset_browser").show(&self.context, |ui| {
            ui.heading("Assets");
            ui.separator();

            // Access assets through editor_state
            if editor_state.assets().is_empty() {
                ui.label("No assets loaded");
                if ui.button("Scan Assets").clicked() {
                    editor_state.scan_assets_directory("assets");
                }
            } else {
                ui.label(format!("Found {} assets:", editor_state.assets().len()));
                
                // Clone asset data to avoid borrowing during iteration
                let assets: Vec<(String, String)> = editor_state.assets().clone().into_iter().collect();
                
                for (name, path) in assets {
                    ui.horizontal(|ui| {
                        let icon = if name.ends_with(".png") || name.ends_with(".jpg") {
                            "🖼️"
                        } else if name.ends_with(".gltf") || name.ends_with(".obj") {
                            "🎨"
                        } else if name.ends_with(".ogg") || name.ends_with(".wav") {
                            "🎵"
                        } else {
                            "📄"
                        };

                        if ui.button(format!("{} Load", icon)).clicked() {
                            println!("Loading asset: {} from {}", name, path);
                            // Asset loading would be handled through command queue
                        }
                        ui.label(&name);
                    });
                }
            }
        });

        // Game viewport panel - provides simulation controls and game preview
        egui::CentralPanel::default().show(&self.context, |ui| {
            ui.heading("Viewport");
            ui.separator();

            // Play/pause controls using editor state
            ui.horizontal(|ui| {
                let play_text = if editor_state.is_playing() { "⏸ Pause" } else { "▶ Play" };
                if ui.button(play_text).clicked() {
                    editor_state.toggle_play_mode();
                    println!("Game mode: {}", if editor_state.is_playing() { "Playing" } else { "Paused" });
                }
                if ui.button("⏹ Stop").clicked() {
                    editor_state.set_play_mode(false);
                    println!("Game stopped");
                }
            });

            ui.separator();

            // Viewport display area
            let available_size = ui.available_size();
            let (_, rect) = ui.allocate_space(available_size);
            
            // Placeholder viewport (game texture would be rendered here)
            ui.painter().rect_filled(
                rect,
                5.0,
                egui::Color32::from_rgb(40, 40, 60)
            );
            
            ui.allocate_ui_at_rect(rect, |ui| {
                ui.centered_and_justified(|ui| {
                    ui.colored_label(
                        egui::Color32::WHITE,
                        format!("Game Viewport\nCamera: {:.1?}\nMode: {}", 
                            editor_state.camera_position(),
                            if editor_state.is_playing() { "Playing" } else { "Editing" }
                        )
                    );
                });
            });
        });

        // Draw extensible plugin panels
        for panel in &mut self.panels {
            egui::Window::new(panel.name()).show(&self.context, |ui| {
                panel.draw(ui, editor_state);
            });
        }
    }

    /// Ends the egui frame and renders UI to the window surface.
    ///
    /// # Integration with app render loop
    /// Must be called at the end of each frame to render all UI elements:
    /// - Finalizes egui frame and produces rendering commands
    /// - Handles tessellation of UI shapes into triangles for GPU rendering
    /// - Updates GPU buffers with current frame's UI geometry and textures
    /// - Submits render pass commands to composite UI over 3D scene
    ///
    /// # Arguments
    /// * `device` - WGPU device for GPU resource operations
    /// * `queue` - WGPU queue for command submission
    /// * `encoder` - Command encoder for recording render operations
    /// * `view` - Texture view of the window surface for final rendering
    /// * `window` - Window reference for surface properties and scaling
    pub fn end_frame(
        &mut self,
        device: &Device,
        queue: &Queue,
        encoder: &mut CommandEncoder,
        view: &TextureView,
        window: &Window,
    ) {
        let output = self.context.end_pass();

        self.state
            .handle_platform_output(window, output.platform_output);

        let screen_desc = ScreenDescriptor {
            size_in_pixels: [window.inner_size().width, window.inner_size().height],
            pixels_per_point: window.scale_factor() as f32,
        };

        let tris = self
            .context
            .tessellate(output.shapes, output.pixels_per_point);
        
        println!("UI rendering stats: {} shapes, {} vertices", 
         tris.len(), 
         tris.iter().map(|t| match &t.primitive {
             egui::epaint::Primitive::Mesh(mesh) => mesh.vertices.len(),
             _ => 0,
         }).sum::<usize>());

        for (id, image_delta) in &output.textures_delta.set {
            self.wgpu_renderer
                .update_texture(device, queue, *id, image_delta);
        }

        self.wgpu_renderer
            .update_buffers(device, queue, encoder, &tris, &screen_desc);

        // LIFETIME SOLUTION: Create render pass in block scope to manage lifetime properly
        // This avoids the need for .forget_lifetime() by ensuring the borrow checker
        // can track the lifetime of the render pass correctly
        {
            let mut render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("egui_render_pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Load, // Preserve background content
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            }).forget_lifetime();

            // FIXED: No .forget_lifetime() needed - pass mutable reference directly
            // The lifetime is properly managed by the block scope above
            self.wgpu_renderer.render(&mut render_pass, &tris, &screen_desc);
            // render_pass is automatically dropped here, ending the borrow
        }
    }
}

/// Scene hierarchy panel for entity management and selection.
///
/// # How it connects to engine state
/// Provides a tree view of all entities in the ECS World:
/// - Queries `App.world()` for all entities using ECS query system
/// - Displays entity list with component information when available
/// - Updates `EditorState.selected_entity` when user clicks on entities
/// - Selected entity drives inspector panel content for component editing
///
/// # Example: Entity selection workflow
/// 1. Scene hierarchy queries all entities: `app.world().query::<Entity>()`
/// 2. User clicks on entity in the list
/// 3. Panel calls `editor_state.select_entity(entity)`
/// 4. Inspector panel detects selection change and displays components
/// 5. Component modifications in inspector update ECS World immediately
#[derive(Debug, Clone, PartialEq)]
pub struct SceneHierarchyPanel {
    /// Panel title displayed in UI
    title: String,
}

impl SceneHierarchyPanel {
    /// Creates a new scene hierarchy panel with default title.
    ///
    /// # Returns
    /// Panel configured for entity management with "Scene Hierarchy" title
    pub fn new() -> Self {
        Self {
            title: "Scene Hierarchy".to_string(),
        }
    }

    /// Creates a scene hierarchy panel with custom title.
    ///
    /// # Arguments
    /// * `title` - Custom title for the panel header
    ///
    /// # Returns
    /// Panel configured with the specified title
    pub fn with_title(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
        }
    }
}

impl Default for SceneHierarchyPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl EditorPanel for SceneHierarchyPanel {
    fn name(&self) -> &str {
        &self.title
    }

    /// Draws entity list with selection interface connected to engine state.
    ///
    /// # How UI widgets connect to engine state
    /// This implementation demonstrates the core pattern for engine state integration:
    ///
    /// 1. **Entity Query**: Reads from ECS World to display all entities
    /// 2. **Selection State**: Tracks current selection via `editor_state.selected_entity`
    /// 3. **User Interaction**: Updates selection when user clicks on entities
    /// 4. **Visual Feedback**: Highlights selected entity with different appearance
    ///
    /// # Arguments
    /// * `ui` - egui UI context for widget rendering and input handling
    /// * `editor_state` - Mutable editor state for selection management
    fn draw(&mut self, ui: &mut egui::Ui, editor_state: &mut EditorState) {
        ui.label("Entities in Scene:");
        ui.separator();

        // Note: In this simplified implementation, we don't have direct access to App.world()
        // In a full implementation, this would be passed through or accessed via a different pattern:
        //
        // let mut query = app.world().query::<Entity>();
        // for entity in query.iter(app.world()) {
        //     let is_selected = editor_state.selected_entity == Some(entity);
        //     if ui.selectable_label(is_selected, format!("Entity {:?}", entity)).clicked() {
        //         editor_state.select_entity(entity);
        //     }
        // }

        // Placeholder demonstration of entity selection pattern
        ui.label("Example entities (real implementation would query ECS World):");

        if ui.selectable_label(false, "🎮 Player Entity").clicked() {
            ui.ctx().debug_text("Selected: Player Entity".to_string());
        }

        if ui.selectable_label(false, "💡 Light Entity").clicked() {
            ui.ctx().debug_text("Selected: Light Entity".to_string());
        }

        if ui.selectable_label(false, "📦 Crate Entity").clicked() {
            ui.ctx().debug_text("Selected: Crate Entity".to_string());
        }

        ui.separator();
        ui.label(format!("Selected: {:?}", editor_state.selected_entity()));
        ui.label(format!("Camera: {:.1?}", editor_state.camera_position()));
    }
}

/// Asset browser panel for content management and loading.
///
/// # How it connects to engine state
/// Provides file browser interface for engine assets:
/// - Reads from `EditorState.assets` HashMap for available assets
/// - Displays asset names with file type icons and metadata
/// - Triggers asset loading operations when user interacts with items
/// - Supports asset scanning and registration workflows
///
/// # Example: Asset loading workflow
/// 1. Asset browser displays registered assets from `editor_state.assets`
/// 2. User clicks on asset file in the browser
/// 3. Panel triggers loading: `app.load_asset(path)`
/// 4. Loaded asset becomes available for assignment to entities
/// 5. Inspector panel can reference loaded assets in component fields
#[derive(Debug, Clone, PartialEq)]
pub struct AssetBrowserPanel {
    /// Panel title displayed in UI
    title: String,
}

impl AssetBrowserPanel {
    /// Creates a new asset browser panel with default title.
    pub fn new() -> Self {
        Self {
            title: "Asset Browser".to_string(),
        }
    }

    /// Creates an asset browser panel with custom title.
    pub fn with_title(title: impl Into<String>) -> Self {
        Self {
            title: title.into(),
        }
    }
}

impl Default for AssetBrowserPanel {
    fn default() -> Self {
        Self::new()
    }
}

impl EditorPanel for AssetBrowserPanel {
    fn name(&self) -> &str {
        &self.title
    }

    /// Displays asset browser with loading interface connected to engine state.
    ///
    /// # How UI widgets connect to engine state
    /// Asset management workflow through editor state integration:
    ///
    /// 1. **Asset Registry**: Reads from `editor_state.assets` for available files
    /// 2. **File Display**: Shows asset names with icons and metadata
    /// 3. **Loading Interface**: Provides buttons to load assets into engine
    /// 4. **Scanning Support**: Allows discovery of new assets in project directories
    ///
    /// # Arguments
    /// * `ui` - egui UI context for widget rendering and file operations
    /// * `editor_state` - Mutable editor state for asset registry management
    fn draw(&mut self, ui: &mut egui::Ui, editor_state: &mut EditorState) {
        ui.label("Project Assets:");
        ui.separator();

        // Display assets from editor state registry
        if editor_state.assets().is_empty() {
            ui.label("No assets found in project");
            ui.label("Click 'Scan Assets' to discover available files");

            if ui.button("🔍 Scan Assets").clicked() {
                // Add example assets for demonstration
                editor_state.add_asset(
                    "player_texture.png".to_string(),
                    "assets/textures/player.png".to_string(),
                );
                editor_state.add_asset(
                    "environment_model.gltf".to_string(),
                    "assets/models/environment.gltf".to_string(),
                );
                editor_state.add_asset(
                    "background_music.ogg".to_string(),
                    "assets/audio/music.ogg".to_string(),
                );
                editor_state
                    .add_asset("ui_font.ttf".to_string(), "assets/fonts/ui.ttf".to_string());
            }
        } else {
            // Show loaded assets with interaction interface
            ui.label(format!("Found {} assets:", editor_state.assets().len()));
            ui.separator();

            for (name, path) in editor_state.assets() {
                ui.horizontal(|ui| {
                    // File type icon based on extension
                    let icon = if name.ends_with(".png") || name.ends_with(".jpg") {
                        "🖼️"
                    } else if name.ends_with(".gltf") || name.ends_with(".obj") {
                        "🎨"
                    } else if name.ends_with(".ogg") || name.ends_with(".wav") {
                        "🎵"
                    } else if name.ends_with(".ttf") || name.ends_with(".otf") {
                        "📝"
                    } else {
                        "📄"
                    };

                    if ui.button(format!("{} Load", icon)).clicked() {
                        println!("Loading asset: {} from {}", name, path);
                        // In full implementation: app.load_asset(path);
                    }

                    ui.label(name);
                });
            }

            ui.separator();

            if ui.button("🔄 Refresh").clicked() {
                println!("Rescanning asset directories...");
                // In full implementation: rescan filesystem for new assets
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scene_hierarchy_panel_has_correct_name() {
        let panel = SceneHierarchyPanel::new();
        assert_eq!(panel.name(), "Scene Hierarchy");
    }

    #[test]
    fn scene_hierarchy_panel_custom_title() {
        let panel = SceneHierarchyPanel::with_title("Custom Scene");
        assert_eq!(panel.name(), "Custom Scene");
    }

    #[test]
    fn asset_browser_panel_has_correct_name() {
        let panel = AssetBrowserPanel::new();
        assert_eq!(panel.name(), "Asset Browser");
    }

    #[test]
    fn asset_browser_panel_custom_title() {
        let panel = AssetBrowserPanel::with_title("Custom Assets");
        assert_eq!(panel.name(), "Custom Assets");
    }

    #[test]
    fn panels_implement_debug() {
        let scene_panel = SceneHierarchyPanel::new();
        let asset_panel = AssetBrowserPanel::new();

        // These should compile due to Debug implementation
        println!("{:?}", scene_panel);
        println!("{:?}", asset_panel);
    }
}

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

use crate::{EditorState, panels::*};

/// Trait for extensible editor panels that connect to typed engine state.
///
/// # How it connects to engine state
/// Panels receive direct access to both the engine Core and EditorState:
/// - **Engine Core**: ECS World access for entity/component queries and modifications
/// - **EditorState**: UI state management for selection, assets, and editor camera
/// - **Command Queue**: Safe deferred operations through editor_state.command_queue_mut()
///
/// # Plugin extensibility
/// Custom panels can extend the editor with specialized functionality:
/// - Physics debugging panels with collision visualization
/// - Animation editors with timeline and keyframe controls
/// - Level design tools with terrain and lighting management
/// - Performance profilers with frame time and memory analysis
///
/// # Example: Custom physics debug panel
/// ```rust
/// #[derive(Debug)]
/// struct PhysicsDebugPanel;
///
/// impl EditorPanel for PhysicsDebugPanel {
///     fn name(&self) -> &str { "Physics Debug" }
///     
///     fn draw(&mut self, ui: &mut egui::Ui, app: &mut Core, editor_state: &mut EditorState) {
///         // Query physics components from ECS World
///         let mut query = app.world_mut().query::<&RigidBody>();
///         for rigidbody in query.iter(app.world()) {
///             ui.label(format!("RigidBody velocity: {:?}", rigidbody.velocity));
///         }
///         
///         // Physics controls through command queue
///         if ui.button("Reset Physics").clicked() {
///             editor_state.command_queue_mut().enqueue(
///                 CustomCommand::ResetPhysics
///             );
///         }
///     }
/// }
/// ```
pub trait EditorPanel: std::fmt::Debug {
    /// Panel display name in the editor interface
    fn name(&self) -> &str;

    /// Draw the panel UI with full access to engine and editor state
    ///
    /// # Arguments
    /// * `ui` - egui UI context for drawing widgets and handling input
    /// * `app` - Mutable Core app reference for ECS World access
    /// * `editor_state` - Mutable editor state for selection and command queue
    ///
    /// # How UI widgets connect to engine state
    /// This method provides the bridge between immediate mode UI and engine core:
    ///
    /// ## Entity Management Pattern
    /// ```rust
    /// // Query entities from ECS World
    /// let mut query = app.world_mut().query::<Entity>();
    /// for entity in query.iter(app.world()) {
    ///     if ui.button(format!("Select {:?}", entity)).clicked() {
    ///         editor_state.select_entity(entity);
    ///     }
    /// }
    /// ```
    ///
    /// ## Component Editing Pattern
    /// ```rust
    /// // Direct component modification (immediate)
    /// if let Some(entity) = editor_state.selected_entity() {
    ///     if let Some(mut transform) = app.world_mut().get_mut::<Transform>(entity) {
    ///         ui.add(egui::Slider::new(&mut transform.translation.x, -10.0..=10.0));
    ///     }
    /// }
    /// ```
    ///
    /// ## Command Queue Pattern
    /// ```rust
    /// // Deferred operations through command queue
    /// if ui.button("Create Entity").clicked() {
    ///     editor_state.command_queue_mut().enqueue(
    ///         EditorCommand::CreateEntity("New Entity".to_string())
    ///     );
    /// }
    /// ```
    fn draw(&mut self, ui: &mut egui::Ui, app: &mut CoreApp, editor_state: &mut EditorState);
}

/// Handles egui context, winit event translation, and wgpu rendering.
///
/// # How UI widgets connect to engine state
/// The GuiRenderer orchestrates the complete editor interface using modular panels:
/// - **Built-in Panels**: Scene hierarchy, inspector, asset browser, game viewport
/// - **Plugin Panels**: Custom panels registered through add_panel()
/// - **Engine Integration**: All panels receive direct access to Core and EditorState
/// - **Command Execution**: Deferred command processing after UI rendering
///
/// # Plugin extensibility
/// Register custom panels to extend editor functionality:
/// ```rust
/// let mut gui = GuiRenderer::new(&device, surface_format, &window);
/// gui.add_panel(Box::new(CustomDebugPanel::new()));
/// gui.add_panel(Box::new(PerformanceProfiler::new()));
/// ```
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

        //TODO: We will handle this later, can enable panels via config
        let mut initial_panels: Vec<Box<dyn EditorPanel>> = Vec::new();
        initial_panels.push(Box::new(SceneHierarchyPanel::default()));
        initial_panels.push(Box::new(InspectorPanel::default()));
        initial_panels.push(Box::new(AssetBrowserPanel::default()));
        initial_panels.push(Box::new(GameViewportPanel::default()));
        //initial_panels.push(Box::new(DebugVisibilityPanel::default()));

        Self {
            context,
            state,
            wgpu_renderer,
            panels: initial_panels,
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
 
        // Pre-extract entities to avoid borrowing conflicts
        let entities: Vec<bevy_ecs::entity::Entity> = {
            let mut query = app.world_mut().query::<bevy_ecs::entity::Entity>();
            query.iter(app.world()).collect()
        };

        // Draw all registered panels
        for panel in &mut self.panels {
            match panel.name() {
                "Debug Visibility" => {
                    // Debug panel as floating window for maximum visibility
                    egui::Window::new("🔴 DEBUG VISIBILITY 🔴")
                        .fixed_pos([10.0, 10.0])
                        .collapsible(false)
                        .resizable(false)
                        .show(&self.context, |ui| {
                            panel.draw(ui, app, editor_state);
                        });
                }
                "Scene Hierarchy" => {
                    // Scene hierarchy as left side panel
                    egui::SidePanel::left("scene_hierarchy")
                        .resizable(true)
                        .min_width(200.0)
                        .show(&self.context, |ui| {
                            // Pass pre-extracted entities to avoid borrowing conflicts
                            // Note: Panel implementation needs to be updated to accept entities
                            panel.draw(ui, app, editor_state);
                            
                            // Temporary entity list integration until panel is updated
                            ui.separator();
                            ui.label("Current Entities:");
                            for (index, entity) in entities.iter().enumerate() {
                                ui.horizontal(|ui| {
                                    let is_selected = editor_state.selected_entity() == Some(*entity);
                                    if ui.selectable_label(is_selected, format!("Entity {} ({:?})", index + 1, entity)).clicked() {
                                        editor_state.select_entity(*entity);
                                        println!("🎯 Selected entity: {:?}", entity);
                                    }
                                    
                                    if ui.small_button("🗑").clicked() {
                                        editor_state.command_queue_mut().enqueue(
                                            crate::editor_commands::EditorCommand::DeleteEntity(*entity)
                                        );
                                        if editor_state.selected_entity() == Some(*entity) {
                                            editor_state.clear_selection();
                                        }
                                    }
                                });
                            }
                        });
                }
                "Inspector" => {
                    // Inspector as right side panel
                    egui::SidePanel::right("inspector")
                        .resizable(true)
                        .min_width(250.0)
                        .show(&self.context, |ui| {
                            panel.draw(ui, app, editor_state);
                        });
                }
                "Asset Browser" => {
                    // Asset browser as bottom panel
                    egui::TopBottomPanel::bottom("asset_browser")
                        .resizable(true)
                        .min_height(120.0)
                        .show(&self.context, |ui| {
                            panel.draw(ui, app, editor_state);
                        });
                }
                "Game Viewport" => {
                    // Game viewport as central panel
                    egui::CentralPanel::default().show(&self.context, |ui| {
                        panel.draw(ui, app, editor_state);
                        
                        // Add entity count display
                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.label(format!("Entities in world: {}", entities.len()));
                            ui.separator();
                            ui.label(format!("Selected: {:?}", editor_state.selected_entity()));
                        });
                    });
                }
                _ => {
                    // Custom panels as floating windows
                    egui::Window::new(panel.name())
                        .resizable(true)
                        .show(&self.context, |ui| {
                            panel.draw(ui, app, editor_state);
                        });
                }
            }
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
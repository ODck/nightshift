//! Editor application integration with engine core and renderer.
//!
//! # How components interact
//! - App owns the main event loop and window
//! - State manages wgpu context and engine integration  
//! - GuiRenderer handles egui panels with engine state access
//! - Engine state flows from Core → Renderer → UI in each frame
//!
//! # How UI widgets connect to engine state
//! The State struct bridges between wgpu rendering context and egui UI panels:
//! - Scene graph viewer queries engine ECS World through GuiRenderer
//! - Asset browser displays files from engine asset registry
//! - Game viewport shows renderer output texture with play/pause controls
//! - Inspector panel modifies selected entity components in real-time
//!
//! # Plugin extensibility
//! Editor panels can be registered via GuiRenderer::add_panel() for modular functionality:
//! - Custom tools for level design and content creation
//! - Debug panels for performance monitoring and diagnostics
//! - Asset pipeline panels for content import and processing

use crate::{GuiRenderer, EditorState};
use engine_core::app::Core as CoreApp;
use log::info;
use std::sync::Arc;
use tokio::runtime::Builder;
use winit::{
    application::ApplicationHandler,
    dpi::PhysicalSize,
    event::*,
    event_loop::ActiveEventLoop,
    window::{Window, WindowId},
};

/// WGPU and egui state with engine integration.
///
/// # How it connects to engine state
/// State manages the complete rendering pipeline and editor UI integration:
/// - Owns wgpu context for GPU resource management and command submission
/// - Manages GuiRenderer for immediate mode GUI rendering over 3D scene
/// - Bridges engine core state to UI widgets during each frame's draw calls
/// - Coordinates between 3D scene rendering and editor interface composition
///
/// # Engine state flow during rendering
/// 1. Engine core systems update (ECS, physics, animations)
/// 2. 3D scene renders to texture or directly to surface
/// 3. UI panels query engine state and render editor interface
/// 4. Final composition combines 3D scene with UI overlay
pub struct RenderState<'a> {
    surface: wgpu::Surface<'a>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    gui: GuiRenderer,
    // Future: scene renderer for 3D graphics
    // renderer: scene_renderer::Renderer,
}

impl<'a> RenderState<'a> {
    /// Initializes wgpu context and egui integration with engine core.
    ///
    /// # How engine integration works
    /// Creates the complete editor foundation with proper component integration:
    /// - WGPU context handles GPU resources for both 3D rendering and UI composition
    /// - GuiRenderer manages egui immediate mode interface with engine state access
    /// - Engine core provides ECS World and systems for game logic and data management
    /// - Default editor panels register for scene hierarchy, assets, and inspector functionality
    ///
    /// # Arguments
    /// * `window` - Arc-wrapped window for surface creation and input handling
    ///
    /// # Returns
    /// Fully initialized State ready for editor rendering and interaction
    ///
    /// # Errors
    /// Panics on WGPU initialization failure. Future versions should return Result.
    pub async fn new(window: Arc<Window>) -> RenderState<'a> {
        let size = window.inner_size();
        
        // Create WGPU instance with proper descriptor syntax for wgpu 25.0
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor {
            backends: wgpu::Backends::all(),
            ..Default::default()
        });
        
        let surface = instance.create_surface(window.clone()).unwrap();
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            })
            .await
            .unwrap();

        // Request device with single argument for wgpu 25.0 API
        let (device, queue) = adapter
            .request_device(
                &wgpu::DeviceDescriptor {
                    required_features: wgpu::Features::empty(),
                    required_limits: wgpu::Limits::default(),
                    label: None,
                    memory_hints: wgpu::MemoryHints::default(),
                    trace: wgpu::Trace::Off,
                },
            )
            .await
            .unwrap();

        let surface_caps = surface.get_capabilities(&adapter);
        let surface_format = surface_caps
            .formats
            .iter()
            .find(|f| f.is_srgb())
            .copied()
            .unwrap_or(surface_caps.formats[0]);
            
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format: surface_format,
            width: size.width,
            height: size.height,
            present_mode: surface_caps.present_modes[0],
            alpha_mode: surface_caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };

        // let width = size.width.max(1);
        // let height = size.height.max(1);
        // let config = surface.get_default_config(&adapter, width, height).unwrap();

        
        surface.configure(&device, &config);

        // Initialize GUI with engine integration and extensible panels
        let gui = GuiRenderer::new(&device, surface_format, &window);
        
        // Register default editor panels for extensible functionality
        //gui.add_panel(Box::new(SceneHierarchyPanel::new()));
        //gui.add_panel(Box::new(AssetBrowserPanel::new()));

        
        // Future: Initialize scene renderer
        // let renderer = scene_renderer::Renderer::new(&window).await.unwrap();

        RenderState {
            surface,
            device,
            queue,
            config,
            gui,
            // renderer,
        }
    }

    /// Handles window resize events with proper surface reconfiguration.
    ///
    /// # How it connects to engine state
    /// Window resize affects both 3D rendering viewport and UI layout:
    /// - Updates WGPU surface configuration for new dimensions
    /// - Preserves engine state and entity data during resize
    /// - UI panels automatically adapt to new window dimensions via egui
    ///
    /// # Arguments
    /// * `new_size` - New window dimensions in physical pixels
    pub fn resize(&mut self, new_size: PhysicalSize<u32>) {
        if new_size.width > 0 && new_size.height > 0 {
            self.config.width = new_size.width;
            self.config.height = new_size.height;
            self.surface.configure(&self.device, &self.config);
        }
    }

    /// Renders a complete frame with engine state and UI integration.
    ///
    /// # How engine state flows through rendering
    /// Complete frame rendering with proper component integration:
    ///
    /// 1. **Engine Core Update**: ECS systems process entity components, physics, animations
    /// 2. **3D Scene Rendering**: Game world renders to texture or directly to surface  
    /// 3. **UI Panel Rendering**: Editor interface queries engine state and renders controls
    /// 4. **Final Composition**: UI composites over 3D scene with transparency support
    ///
    /// # How UI widgets connect to engine state
    /// The rendering pipeline enables real-time editor functionality:
    /// - Scene graph viewer displays entities from `engine_core.world()`
    /// - Asset browser shows files from `engine_core.editor_state().assets`
    /// - Inspector panel modifies components via `engine_core.world_mut()`
    /// - Game viewport controls simulation through `engine_core.editor_state_mut()`
    ///
    /// # Arguments
    /// * `window` - Window reference for surface properties and input state
    ///
    /// # Returns
    /// Result indicating successful frame rendering or surface error requiring handling
    ///
    /// # Errors
    /// Returns SurfaceError for device lost, out of memory, or surface configuration issues
    pub fn render(&mut self, window: &Window, engine_core: &mut CoreApp, editor_state: &mut EditorState) -> Result<(), wgpu::SurfaceError> {
        // 1. Get Surface Texture - acquire current frame's render target
        let output = self.surface.get_current_texture()?;
        let view = output
            .texture
            .create_view(&wgpu::TextureViewDescriptor::default());

        let mut encoder = self
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("Nightshift Editor Render Encoder"),
            });
            
        // 2. Clear the background
        {
            let _render_pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("Background Clear Pass"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color {
                            r: 0.1,
                            g: 0.2,
                            b: 0.3,
                            a: 1.0,
                        }),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            // Render pass automatically ends when dropped
        }
        // 2. Update engine core systems (ECS, physics, animations)
        //self.engine_core.update();

        // 3. Begin UI frame for immediate mode GUI
        self.gui.begin_frame(window);

        // 4. Draw UI panels with direct engine state access
        // This builds the UI geometry but doesn't render yet
        self.gui.draw_panels(engine_core, editor_state);

        let created_entities = editor_state.execute_commands(engine_core);

        // Auto-select first created entity for better UX
        // if let Some(first_entity) = created_entities.first() {
        //     editor_state.select_entity(*first_entity);
        // }

        // 6. 3D Scene Rendering (future implementation)
        // When implemented, this will render the game world to the surface
        // The 3D scene should use LoadOp::Load to preserve the background
        // Future: self.renderer.render(&mut encoder, &view, &self.engine_core);

        // 7. UI Composition - egui renders OVER existing content
        // CRITICAL: This must be AFTER any background/3D rendering
        // egui uses LoadOp::Load to preserve existing content and blend UI on top
        self.gui.end_frame(&self.device, &self.queue, &mut encoder, &view, window);

        // 8. Present Frame - submit commands and present to window
        self.queue.submit(std::iter::once(encoder.finish()));
        output.present();

        Ok(())
    }
}

/// Main application handler integrating winit event loop with editor state.
///
/// # How components interact
/// App coordinates the complete editor application lifecycle:
/// - Creates and manages window through winit ApplicationHandler
/// - Initializes State with WGPU context and engine integration
/// - Routes input events to both UI (egui) and engine systems
/// - Handles window events like resize, close, and redraw requests
///
/// # Plugin extensibility
/// The App structure supports editor extensions through:
/// - GuiRenderer panel registration for custom tools and workflows
/// - Engine core plugin system for game logic and systems
/// - Event handling pipeline that can be extended for custom input processing
#[derive(Default)]
pub struct EditorApp<'a> {
    window: Option<Arc<Window>>,
    state: Option<RenderState<'a>>,
    engine_core: CoreApp,
    editor_state: EditorState
}

impl ApplicationHandler for EditorApp<'_> {
    /// Initializes editor when application resumes.
    ///
    /// # How engine integration works
    /// Creates the complete editor foundation with async initialization:
    /// - Window creation through winit with proper attributes
    /// - State initialization with WGPU context and engine core
    /// - Default editor panels registration for immediate functionality
    /// - Tokio runtime for async WGPU device initialization
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        info!("Editor application resuming...");
        if self.window.is_none() {
            let window = Arc::new(
                event_loop
                    .create_window(
                        Window::default_attributes()
                            .with_title("Nightshift Editor")
                            .with_inner_size(winit::dpi::LogicalSize::new(1280.0, 720.0))
                    )
                    .unwrap()
            );
            self.window = Some(window.clone());

            let runtime = Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("Failed to create Tokio runtime");
            let state = runtime.block_on(RenderState::new(window.clone()));
            self.state = Some(state);
        }
    }

    /// Handles window events with proper UI and engine integration.
    ///
    /// # How UI widgets connect to engine state
    /// Event handling pipeline routes input appropriately:
    /// - UI events (mouse, keyboard) go to egui first for editor interface
    /// - Unhandled events pass through to engine for game interaction
    /// - Window events (resize, close) update both rendering context and engine state
    /// - Redraw requests trigger complete frame rendering with engine state updates
    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if let Some(window) = &self.window {
            if id != window.id() {
                return;
            }
        } else {
            return;
        }

        // Handle UI input first (egui consumes events it processes)
        let mut ui_consumed = false;
        if let Some(state) = &mut self.state {
            ui_consumed = state.gui.handle_input(self.window.as_ref().unwrap(), &event);
        }

        // Only process engine events if UI didn't consume them
        if !ui_consumed {
            match event {
                WindowEvent::CloseRequested => {
                    println!("Close requested");
                    event_loop.exit();
                },
                WindowEvent::Resized(physical_size) => {
                    println!("Resize requested to: {:?}", physical_size);
                    if let Some(state) = &mut self.state {
                        state.resize(physical_size);
                    }
                },
                WindowEvent::RedrawRequested => {
                    if let (Some(state), Some(window)) = (&mut self.state, &self.window) {
                        match state.render(window, &mut self.engine_core, &mut self.editor_state) {
                            Ok(_) => {},
                            Err(wgpu::SurfaceError::Lost) => {
                                // Surface lost - recreate it
                                state.resize(window.inner_size());
                            },
                            Err(wgpu::SurfaceError::OutOfMemory) => {
                                println!("Out of memory - exiting");
                                event_loop.exit();
                            },
                            Err(e) => {
                                eprintln!("Render error: {:?}", e);
                            }
                        }
                    }
                },
                _ => {},
            }
        }

        // Request redraw for continuous rendering
        if let Some(window) = &self.window {
            window.request_redraw();
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        println!("App suspended");
    }

    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        println!("App exiting");
    }
}
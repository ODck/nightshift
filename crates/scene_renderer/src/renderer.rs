use wgpu::{Device, Queue, RenderPipeline, Surface, SurfaceConfiguration, SurfaceError};
use winit::window::Window;

/// The main graphics renderer for Nightshift.
///
/// This struct owns the GPU device, command queue, and window surface.
/// It is responsible for drawing frames and managing graphics resources.
///
/// # External Dependencies
/// - [wgpu](https://github.com/gfx-rs/wgpu): Safe and portable GPU abstraction.
/// - [winit](https://github.com/rust-windowing/winit): Cross-platform window creation.
///
/// # Example
/// ```
/// # use scene_renderer::renderer::Renderer;
/// # use winit::window::Window;
/// # fn create(window: &Window) -> Result<(), wgpu::SurfaceError> {
/// let renderer = Renderer::new(window)?;
/// # Ok(())
/// # }
/// ```
#[derive(Debug)]
pub struct Renderer<'a> {
    device: Device,
    queue: Queue,
    surface: Surface<'a>,
    pipeline: Option<RenderPipeline>,
    config: SurfaceConfiguration,
}

impl<'a> Renderer<'a> {
    /// Creates a new renderer from a winit window.
    ///
    /// # Errors
    /// Returns `SurfaceError` if the surface or device cannot be created.
    pub async fn new(window: &'a Window) -> Result<Self, SurfaceError> {
        let size = window.inner_size();
        let instance = wgpu::Instance::new(&wgpu::InstanceDescriptor::from_env_or_default());
        let surface = instance.create_surface(window).unwrap();
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::default(),
                force_fallback_adapter: false,
                compatible_surface: Some(&surface),
            })
            .await
            .map_err(|_| SurfaceError::Timeout)?;
        let mut limits =
            wgpu::Limits::downlevel_webgl2_defaults().using_resolution(adapter.limits());
        limits.max_push_constant_size = 128; // Set a reasonable size for push constants (in bytes)

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor {
                label: None,
                required_features: wgpu::Features::empty(),
                required_limits: limits,
                memory_hints: wgpu::MemoryHints::MemoryUsage,
                trace: wgpu::Trace::Off,
            })
            .await
            .map_err(|_| SurfaceError::Timeout)?;

        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .unwrap();
        surface.configure(&device, &config);

        Ok(Self {
            device,
            queue,
            surface,
            pipeline: None, // Pipeline will be created later when needed
            config,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use winit::event_loop::EventLoop;

    #[test]
    fn renderer_struct_debug() {
        // Just checks that Renderer implements Debug
        fn assert_debug<T: std::fmt::Debug>() {}
        assert_debug::<Renderer>();
    }
}
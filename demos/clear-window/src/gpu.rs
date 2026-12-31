use std::sync::Arc;

use wgpu::CurrentSurfaceTexture;
use winit::{dpi::PhysicalSize, event_loop::ActiveEventLoop, window::Window};

/// How much red, green, and blue light to show, each from 0.0 to 1.0.
const BACKGROUND: wgpu::Color = wgpu::Color {
    r: 0.05,
    g: 0.02,
    b: 0.15,
    a: 1.0,
};

/// Everything needed to draw into one window.
pub struct Gpu {
    window: Arc<Window>,
    /// The part of the window that the GPU can draw into.
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
    /// Creates GPU objects, such as command encoders.
    device: wgpu::Device,
    /// Takes finished lists of commands for the GPU to run.
    queue: wgpu::Queue,
}

impl Gpu {
    pub async fn new(window: Arc<Window>, event_loop: &ActiveEventLoop) -> Self {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_with_display_handle(
            Box::new(event_loop.owned_display_handle()),
        ));
        let surface = instance
            .create_surface(window.clone())
            .expect("the window should accept GPU drawing");
        let adapter = instance
            .request_adapter(&wgpu::RequestAdapterOptions {
                compatible_surface: Some(&surface),
                ..Default::default()
            })
            .await
            .expect("this computer should have a GPU that wgpu supports");
        let info = adapter.get_info();
        println!("Drawing with {} through {}", info.name, info.backend);

        let (device, queue) = adapter
            .request_device(&wgpu::DeviceDescriptor::default())
            .await
            .expect("the GPU should accept a connection");

        let size = window.inner_size();
        let mut config = surface
            .get_default_config(&adapter, size.width.max(1), size.height.max(1))
            .expect("the GPU should be able to draw into this window");
        // An sRGB format makes the GPU convert amounts of light into screen values for us.
        // Without this line, the same numbers could look different on another computer.
        config.format = config.format.add_srgb_suffix();
        surface.configure(&device, &config);

        Self {
            window,
            surface,
            config,
            device,
            queue,
        }
    }

    pub fn request_redraw(&self) {
        self.window.request_redraw();
    }

    pub fn resize(&mut self, size: PhysicalSize<u32>) {
        // A minimized window can report a size of zero, which the GPU rejects.
        if size.width == 0 || size.height == 0 {
            return;
        }
        self.config.width = size.width;
        self.config.height = size.height;
        self.surface.configure(&self.device, &self.config);
        self.request_redraw();
    }

    pub fn draw(&mut self) {
        let frame = match self.surface.get_current_texture() {
            CurrentSurfaceTexture::Success(frame) | CurrentSurfaceTexture::Suboptimal(frame) => {
                frame
            }
            CurrentSurfaceTexture::Occluded => return,
            CurrentSurfaceTexture::Timeout => return self.request_redraw(),
            CurrentSurfaceTexture::Outdated => {
                self.surface.configure(&self.device, &self.config);
                return self.request_redraw();
            }
            error @ (CurrentSurfaceTexture::Lost | CurrentSurfaceTexture::Validation) => {
                panic!("the window can no longer be drawn into: {error:?}")
            }
        };
        let view = frame.texture.create_view(&Default::default());

        // The CPU only records commands here. The GPU runs them after `submit`.
        let mut encoder = self.device.create_command_encoder(&Default::default());
        // The pass does nothing except clear, so it can end as soon as it begins.
        encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations {
                    load: wgpu::LoadOp::Clear(BACKGROUND),
                    store: wgpu::StoreOp::Store,
                },
            })],
            ..Default::default()
        });
        self.queue.submit([encoder.finish()]);
        self.queue.present(frame);
    }
}

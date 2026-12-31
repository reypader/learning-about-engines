use std::sync::Arc;

use winit::{
    application::ApplicationHandler, event::WindowEvent, event_loop::ActiveEventLoop,
    window::Window, window::WindowId,
};

use crate::gpu::Gpu;

/// Listens to the window. In Java terms, `ApplicationHandler` is the listener interface,
/// and winit owns the loop that calls it.
#[derive(Default)]
pub struct App {
    /// `None` until winit says that a window may be created.
    gpu: Option<Gpu>,
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gpu.is_some() {
            return;
        }
        let attributes = Window::default_attributes().with_title("Clear window");
        let window = event_loop
            .create_window(attributes)
            .expect("the window should open");
        // Getting a GPU is asynchronous because browsers require it. On the desktop we just wait.
        let gpu = pollster::block_on(Gpu::new(Arc::new(window), event_loop));
        gpu.request_redraw();
        self.gpu = Some(gpu);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        let Some(gpu) = &mut self.gpu else { return };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(size) => gpu.resize(size),
            // macOS refuses to draw while the window is hidden, so draw when it reappears.
            WindowEvent::Occluded(false) => gpu.request_redraw(),
            WindowEvent::RedrawRequested => gpu.draw(),
            _ => {}
        }
    }
}

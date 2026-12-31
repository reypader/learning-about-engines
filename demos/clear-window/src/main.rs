//! Opens a window and fills it with one color. It proves that the setup works:
//! Rust builds, a window opens, and the GPU draws into it.

mod app;
mod gpu;

use app::App;
use winit::{error::EventLoopError, event_loop::EventLoop};

fn main() -> Result<(), EventLoopError> {
    env_logger::init();
    let event_loop = EventLoop::new()?;
    event_loop.run_app(&mut App::default())
}

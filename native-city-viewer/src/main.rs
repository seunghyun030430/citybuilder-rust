mod app;
mod font;
mod layout;
mod renderer;
mod simulation;

use app::NativeViewer;
use winit::event_loop::{ControlFlow, EventLoop};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Poll);

    let mut app = NativeViewer::new(event_loop.owned_display_handle())?;
    event_loop.run_app(&mut app)?;
    Ok(())
}

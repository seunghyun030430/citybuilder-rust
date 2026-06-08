use crate::layout::{build_layout, Vec2};
use crate::renderer::{render_city, Camera};
use crate::simulation::CityRuntime;
use softbuffer::{Context, Surface};
use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::Instant;
use winit::application::ApplicationHandler;
use winit::dpi::{LogicalSize, PhysicalPosition};
use winit::event::{ElementState, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ActiveEventLoop, OwnedDisplayHandle};
use winit::keyboard::{Key, NamedKey};
use winit::window::{Window, WindowAttributes, WindowId};

pub struct NativeViewer {
    context: Context<OwnedDisplayHandle>,
    surface: Option<Surface<OwnedDisplayHandle, Rc<Window>>>,
    window: Option<Rc<Window>>,
    runtime: CityRuntime,
    camera: Camera,
    cursor_position: PhysicalPosition<f64>,
    is_dragging: bool,
    started_at: Instant,
}

impl NativeViewer {
    pub fn new(display: OwnedDisplayHandle) -> Result<Self, softbuffer::SoftBufferError> {
        Ok(Self {
            context: Context::new(display)?,
            surface: None,
            window: None,
            runtime: CityRuntime::new(),
            camera: Camera::new(Vec2::new(0.0, 0.0), 3.5),
            cursor_position: PhysicalPosition::new(0.0, 0.0),
            is_dragging: false,
            started_at: Instant::now(),
        })
    }
}

impl ApplicationHandler for NativeViewer {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let window = Rc::new(
            event_loop
                .create_window(window_attributes())
                .expect("create native 2d viewer window"),
        );
        let surface =
            Surface::new(&self.context, window.clone()).expect("create softbuffer surface");
        self.surface = Some(surface);
        self.window = Some(window);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(window) = self.window.as_ref().cloned() else {
            return;
        };
        if id != window.id() {
            return;
        }

        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::CursorMoved { position, .. } => {
                if self.is_dragging {
                    let dx = position.x - self.cursor_position.x;
                    let dy = position.y - self.cursor_position.y;
                    self.camera.pan(dx as f32, dy as f32);
                    window.request_redraw();
                }
                self.cursor_position = position;
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state,
                ..
            } => {
                self.is_dragging = state == ElementState::Pressed;
            }
            WindowEvent::MouseWheel { delta, .. } => {
                let amount = match delta {
                    MouseScrollDelta::LineDelta(_, y) => y,
                    MouseScrollDelta::PixelDelta(position) => position.y as f32 / 120.0,
                };
                self.camera.zoom(amount, self.cursor_position);
                window.request_redraw();
            }
            WindowEvent::KeyboardInput { event, .. }
                if event.state == ElementState::Pressed
                    && matches!(event.logical_key, Key::Named(NamedKey::Space)) =>
            {
                self.runtime.toggle_pause();
                window.request_redraw();
            }
            WindowEvent::Resized(_) => window.request_redraw(),
            WindowEvent::RedrawRequested => {
                self.runtime.update();
                if let Err(error) = self.draw() {
                    eprintln!("native 2d render failed: {error}");
                    event_loop.exit();
                    return;
                }
                window.request_redraw();
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(window) = self.window.as_ref() {
            window.request_redraw();
        }
    }
}

impl NativeViewer {
    fn draw(&mut self) -> Result<(), softbuffer::SoftBufferError> {
        let Some(window) = self.window.as_ref() else {
            return Ok(());
        };
        let Some(surface) = self.surface.as_mut() else {
            return Ok(());
        };

        let size = window.inner_size();
        let Some(width) = NonZeroU32::new(size.width.max(1)) else {
            return Ok(());
        };
        let Some(height) = NonZeroU32::new(size.height.max(1)) else {
            return Ok(());
        };

        surface.resize(width, height)?;
        let mut buffer = surface.buffer_mut()?;
        let frame_width = buffer.width().get() as usize;
        let frame_height = buffer.len() / frame_width;
        let snapshot = self.runtime.render_snapshot();
        let layout = build_layout(&snapshot);
        render_city(
            &mut buffer,
            frame_width,
            frame_height,
            &snapshot,
            self.runtime.paused,
            &layout,
            &self.camera,
            self.started_at.elapsed().as_secs_f32(),
        );
        buffer.present()
    }
}

fn window_attributes() -> WindowAttributes {
    Window::default_attributes()
        .with_title("City Builder Native 2D")
        .with_inner_size(LogicalSize::new(1280.0, 720.0))
}

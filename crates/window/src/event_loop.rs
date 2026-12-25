// SPDX-License-Identifier: GPL-3.0-or-later

use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    error::OsError,
    event::WindowEvent,
    event_loop::{ActiveEventLoop, ControlFlow, EventLoop},
    window::{Window, WindowId},
};

#[derive(Default)]
struct DesktopApp {
    window: Option<Window>,
    startup_error: Option<OsError>,
}

impl ApplicationHandler for DesktopApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }

        let attributes = Window::default_attributes()
            .with_title("Corvnox Terminal")
            .with_inner_size(LogicalSize::new(960, 600))
            .with_min_inner_size(LogicalSize::new(480, 300))
            .with_resizable(true);

        match event_loop.create_window(attributes) {
            Ok(window) => self.window = Some(window),
            Err(error) => {
                self.startup_error = Some(error);
                event_loop.exit();
            }
        }
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        let is_current_window = self
            .window
            .as_ref()
            .is_some_and(|window| window.id() == window_id);

        if is_current_window
            && matches!(event, WindowEvent::CloseRequested)
        {
            event_loop.exit();
        }
    }
}

pub(crate) fn run() -> Result<(), Box<dyn std::error::Error>> {
    let event_loop = EventLoop::new()?;
    event_loop.set_control_flow(ControlFlow::Wait);

    let mut app = DesktopApp::default();
    event_loop.run_app(&mut app)?;

    if let Some(error) = app.startup_error {
        return Err(error.into());
    }

    Ok(())
}
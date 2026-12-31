// SPDX-License-Identifier: GPL-3.0-or-later

//! Winit event-handler implementation dispatching to focused handlers.

use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;
use winit::window::WindowId;

use super::state::Application;

impl ApplicationHandler for Application {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.resume(event_loop);
    }

    fn window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: WindowId,
        event: WindowEvent,
    ) {
        if !self.is_active_window(window_id) {
            return;
        }
        match event {
            WindowEvent::CloseRequested => {
                if let Some(state) = self.state.as_ref() {
                    state.ws_save_restore();
                }
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                let Some(state) = self.state.as_mut() else {
                    return;
                };
                if let Err(error) = state.resize(size.width, size.height) {
                    self.fail(event_loop, error);
                }
            }
            WindowEvent::ModifiersChanged(modifiers) => self.modifiers = modifiers.state(),
            WindowEvent::KeyboardInput { event, .. } => self.on_key_event(event_loop, &event),
            WindowEvent::Ime(ime) => self.on_ime(event_loop, ime),
            WindowEvent::DroppedFile(path) => {
                let Some(state) = self.state.as_mut() else {
                    return;
                };
                state.ws_handle_dropped_file(&path);
            }
            WindowEvent::Focused(focused) => self.on_focus(event_loop, focused),
            WindowEvent::CursorMoved { position, .. } => self.on_cursor_moved(event_loop, position),
            WindowEvent::MouseInput { state, button, .. } => {
                self.on_mouse_input(event_loop, state, button);
            }
            WindowEvent::MouseWheel { delta, .. } => self.on_mouse_wheel(event_loop, delta),
            WindowEvent::RedrawRequested => {
                let Some(state) = self.state.as_mut() else {
                    return;
                };
                if let Err(error) = state.render() {
                    self.fail(event_loop, error);
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.tick(event_loop);
    }
}

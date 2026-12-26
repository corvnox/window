// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::KeyEvent;
use corvnox_platform::{SpawnSpec, UnixBackend};
use corvnox_session::{Pane, PumpReport, SessionError, SessionHost};

pub(crate) struct SessionBridge {
    host: SessionHost,
}

impl SessionBridge {
    pub(crate) fn spawn(spec: SpawnSpec) -> Result<Self, SessionError> {
        let host = SessionHost::spawn(&UnixBackend::new(), spec)?;
        Ok(Self { host })
    }

    pub(crate) fn pump(&mut self) -> Result<PumpReport, SessionError> {
        let pane = self.host.pane_mut();
        let report = pane.pump()?;
        let _ = pane.take_events();
        Ok(report)
    }

    pub(crate) fn send_key(&mut self, event: &KeyEvent) -> Result<(), SessionError> {
        self.host.pane_mut().send_key(event)
    }

    pub(crate) fn resize(&mut self, cols: u16, rows: u16) -> Result<(), SessionError> {
        self.host.pane_mut().resize(cols, rows)
    }

    pub(crate) fn pane(&self) -> &Pane {
        self.host.pane()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use corvnox_input::KeyCode;
    use corvnox_platform::PtySize;
    use corvnox_render::{CellMetrics, SoftwareRenderer};

    use std::thread;
    use std::time::{Duration, Instant};

    #[test]
    fn shell_keyboard_and_renderer_roundtrip() -> Result<(), Box<dyn std::error::Error>> {
        let spec = SpawnSpec::new("/bin/sh")
            .arg("-c")
            .arg("IFS= read -r line; test \"$line\" = corvnox && printf 'corvnox-ok\\n'")
            .env("TERM", "xterm-256color")
            .size(PtySize::new(24, 80));

        let mut session = SessionBridge::spawn(spec)?;

        for ch in "corvnox".chars() {
            session.send_key(&KeyEvent::char(ch, Default::default()))?;
        }

        session.send_key(&KeyEvent::new(KeyCode::Enter, Default::default()))?;

        let deadline = Instant::now() + Duration::from_secs(5);
        let mut output_bytes = 0;

        loop {
            let report = session.pump()?;
            output_bytes += report.output_bytes;

            if let Some(exit) = report.exit {
                assert!(exit.success());

                if report.eof {
                    break;
                }
            }

            if Instant::now() >= deadline {
                return Err(std::io::Error::other("Shell roundtrip timed out").into());
            }

            thread::sleep(Duration::from_millis(10));
        }

        assert!(output_bytes > 0);

        let renderer = SoftwareRenderer::new(CellMetrics::DEFAULT);
        let _frame = renderer.render(session.pane().terminal())?;

        Ok(())
    }
}

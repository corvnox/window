// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_input::KeyEvent;
use corvnox_platform::{SpawnSpec, UnixBackend};
use corvnox_session::{Pane, PumpReport, SessionError, SessionHost};

pub(crate) struct SessionBridge {
    host: SessionHost,
}

impl SessionBridge {
    #[cfg(test)]
    pub(crate) fn spawn(spec: SpawnSpec) -> Result<Self, SessionError> {
        Self::spawn_with_colors(spec, corvnox_session::TerminalColors::default())
    }

    pub(crate) fn spawn_with_colors(
        spec: SpawnSpec,
        colors: corvnox_session::TerminalColors,
    ) -> Result<Self, SessionError> {
        let host = SessionHost::spawn_with_colors(&UnixBackend::new(), spec, colors)?;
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

    pub(crate) fn send_paste(&mut self, text: &str) -> Result<(), SessionError> {
        self.host.pane_mut().send_paste(text)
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

#[cfg(test)]
mod theme_tests {
    use super::SessionBridge;
    use corvnox_platform::{PtySize, SpawnSpec};
    use corvnox_render::{CellMetrics, Rgb8, SoftwareRenderer};
    use corvnox_session::TerminalColors;

    #[test]
    fn configured_background_reaches_renderer() -> Result<(), Box<dyn std::error::Error>> {
        let background = Rgb8::new(21, 21, 33);

        let spec = SpawnSpec::new("/bin/sh")
            .arg("-c")
            .arg("exit 0")
            .size(PtySize::new(4, 8));

        let session = SessionBridge::spawn_with_colors(
            spec,
            TerminalColors {
                background: Some(background),
                ..TerminalColors::default()
            },
        )?;

        let renderer = SoftwareRenderer::new(CellMetrics::DEFAULT);
        let frame = renderer.render(session.pane().terminal())?;

        assert_eq!(frame.pixel(16, 16), Some(background));

        Ok(())
    }
}

#[cfg(test)]
mod render_benchmarks {
    use super::*;
    use crate::config::FontConfig;
    use crate::font::ScalableFont;
    use corvnox_platform::PtySize;
    use corvnox_render::SoftwareRenderer;
    use std::hint::black_box;
    use std::thread;
    use std::time::{Duration, Instant};

    #[test]
    #[ignore = "manual performance benchmark"]
    fn render_benchmark() -> Result<(), Box<dyn std::error::Error>> {
        const SAMPLES: usize = 60;

        let config = FontConfig {
            path: Some("/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf".into()),
            size: 18,
            padding: 12,
            ..FontConfig::default()
        };

        for (cols, rows, colored) in [
            (80_u16, 24_u16, false),
            (160, 48, false),
            (80, 24, true),
            (160, 48, true),
        ] {
            let line: String =
                "Corvnox 0123456789 ABCDEFGHIJKLMNOPQRSTUVWXYZ abcdefghijklmnopqrstuvwxyz +-*/ "
                    .chars()
                    .cycle()
                    .take(usize::from(cols) - 1)
                    .collect();

            let mut payload = String::new();

            for row in 0..rows {
                payload.push_str(if row % 2 == 0 {
                    "\x1b[32m"
                } else {
                    "\x1b[1;34m"
                });

                if colored {
                    payload.push_str(if row % 2 == 0 { "\x1b[45m" } else { "\x1b[46m" });
                }

                payload.push_str(&line);
                payload.push_str("\x1b[0m");

                if row + 1 < rows {
                    payload.push('\n');
                }
            }

            let spec = SpawnSpec::new("/bin/sh")
                .arg("-c")
                .arg("printf '%s' \"$1\"")
                .arg("corvnox-bench")
                .arg(payload.as_str())
                .size(PtySize::new(rows, cols));

            let mut session = SessionBridge::spawn(spec)?;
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
                    return Err(std::io::Error::other("Benchmark input timed out").into());
                }

                thread::sleep(Duration::from_millis(10));
            }

            assert!(output_bytes > 0);

            let (metrics, font) = ScalableFont::load(&config)?;
            let mut font = font.ok_or("Font not loaded")?;
            let renderer = SoftwareRenderer::new(metrics);
            let terminal = session.pane().terminal();

            let start = Instant::now();
            let frame = renderer.render_with_font(terminal, &mut font)?;
            let _ = black_box(frame.pixels());
            let cold = start.elapsed().as_secs_f64() * 1000.0;
            drop(frame);

            for _ in 0..5 {
                let _ = black_box(renderer.render_with_font(terminal, &mut font)?);
            }

            let mut times = Vec::with_capacity(SAMPLES);

            for _ in 0..SAMPLES {
                let start = Instant::now();
                let frame = renderer.render_with_font(terminal, &mut font)?;
                let _ = black_box(frame.pixels());
                times.push(start.elapsed().as_secs_f64() * 1000.0);
            }

            times.sort_by(f64::total_cmp);

            let mean = times.iter().sum::<f64>() / SAMPLES as f64;
            let median = (times[29] + times[30]) / 2.0;
            let p95 = times[56];

            let workload = if colored { "colored" } else { "plain" };
            println!(
                "{workload} | {cols}x{rows} | cold: {cold:.3} ms | mean: {mean:.3} ms | median: {median:.3} ms | p95: {p95:.3} ms"
            );
        }

        Ok(())
    }
}

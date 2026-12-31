// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded subprocess execution with timeout and output caps.

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Runs `helper` with explicit args, capped stdout, timeout; returns stdout.
pub(super) fn run_helper(
    helper: &std::path::Path,
    args: &[&str],
    timeout_ms: u64,
    max_output_bytes: usize,
) -> Result<String, String> {
    let mut command = Command::new(helper);
    command
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = command.spawn().map_err(|error| error.to_string())?;
    let stdout = child.stdout.take().ok_or_else(|| "no stdout".to_owned())?;
    let cap = max_output_bytes.saturating_add(1);
    let reader = std::thread::spawn(move || {
        let mut buffer = Vec::new();
        let mut handle = stdout.take(cap as u64);
        let _ = handle.read_to_end(&mut buffer);
        buffer
    });
    let deadline = Instant::now() + Duration::from_millis(timeout_ms.max(1));
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() >= deadline => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader.join();
                return Err("helper timed out".to_owned());
            }
            Ok(None) => std::thread::sleep(Duration::from_millis(10)),
            Err(error) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = reader.join();
                return Err(error.to_string());
            }
        }
    };
    let bytes = reader.join().map_err(|_| "reader failed".to_owned())?;
    if bytes.len() > max_output_bytes {
        return Err("helper output exceeded limit".to_owned());
    }
    if !status.success() {
        return Err(format!("helper exited with {status}"));
    }
    String::from_utf8(bytes).map_err(|_| "helper output not utf-8".to_owned())
}

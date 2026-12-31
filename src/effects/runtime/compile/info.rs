// SPDX-License-Identifier: GPL-3.0-or-later

//! Shader compilation message formatting.

pub(super) fn compilation_error_messages(info: &wgpu::CompilationInfo) -> Vec<String> {
    info.messages
        .iter()
        .filter(|message| message.message_type == wgpu::CompilationMessageType::Error)
        .map(|message| match &message.location {
            Some(location) => format!(
                "at WGSL line {}:{}: {}",
                location.line_number, location.line_position, message.message
            ),
            None => message.message.clone(),
        })
        .collect()
}

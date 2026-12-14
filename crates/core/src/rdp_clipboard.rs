//! Allowlisted FreeRDP clipboard diagnostics. Raw output is never written to disk.
use std::io::{BufRead, BufReader, Read};

pub type Activity = std::sync::Arc<std::sync::Mutex<Option<ClipboardEvent>>>;

pub const LOG_FILTER: &str = "/log-filters:com.freerdp.channels.cliprdr.client:DEBUG";

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClipboardEvent {
    Ready,
    CopyRequested,
    FileRequested,
    Refused,
}

pub fn clipboard_event(line: &str) -> Option<ClipboardEvent> {
    let (_, message) = line.split_once(" - ")?;
    if line.contains("[com.freerdp.channels.cliprdr.client]") {
        if message == "MonitorReady" {
            return Some(ClipboardEvent::Ready);
        }
        if message == "FileContentsRequest"
            || message.starts_with("ClientFileContentsRequest: streamId:")
        {
            return Some(ClipboardEvent::FileRequested);
        }
        if message == "FormatDataRequest"
            || message.starts_with("ServerFormatDataRequest (")
            || message.starts_with("ClientFormatDataRequest:")
        {
            return Some(ClipboardEvent::CopyRequested);
        }
        if matches!(
            message,
            "local -> remote file copy disabled, ignoring request"
                | "remote -> local file copy disabled, ignoring response"
        ) || message.starts_with("ServerFileContentsResponse failed with error")
        {
            return Some(ClipboardEvent::Refused);
        }
    }
    if line.contains("[com.freerdp.client.sdl.cliprdr]")
        && (message == "File clipboard failed to update"
            || message.starts_with("clipboard data request for format ")
                && message.ends_with(" failed"))
    {
        return Some(ClipboardEvent::Refused);
    }
    None
}

pub fn observe(output: impl Read, mut report: impl FnMut(ClipboardEvent)) {
    let mut output = BufReader::new(output);
    let mut line = Vec::with_capacity(1024);
    loop {
        line.clear();
        match (&mut output).take(1024).read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) => {}
        }
        if let Ok(line) = std::str::from_utf8(&line)
            && let Some(event) = clipboard_event(line.trim_end())
        {
            report(event);
        }
        if !line.ends_with(b"\n") && output.skip_until(b'\n').is_err() {
            return;
        }
    }
}

pub fn validate_freerdp_password(password: &str) -> Result<(), &'static str> {
    if password.is_empty() || password.len() > 511 || password.contains(['\0', '\r', '\n']) {
        return Err("FreeRDP requires a password of 1–511 UTF-8 bytes without NUL or line breaks");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_passwords_that_would_be_truncated_by_freerdp() {
        assert!(validate_freerdp_password(&"é".repeat(255)).is_ok());
        assert!(validate_freerdp_password(&"é".repeat(256)).is_err());
    }
}

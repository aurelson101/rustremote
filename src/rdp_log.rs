//! Local diagnostics. Callers record fixed event names and numeric exit codes only.
use std::io::Write;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};

pub fn event(event: &'static str) {
    let _ = write_event(event, None);
}

pub fn exit(code: i32) {
    let _ = write_event("freerdp_exit", Some(code));
}

fn write_event(event: &'static str, code: Option<i32>) -> std::io::Result<()> {
    let directory = crate::store::Store::directory().map_err(std::io::Error::other)?;
    let directory_info = directory.symlink_metadata()?;
    let uid = unsafe { libc::geteuid() };
    if !directory_info.is_dir() || directory_info.uid() != uid || directory_info.mode() & 0o077 != 0
    {
        return Err(std::io::Error::other("Private profile directory required"));
    }
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .mode(0o600)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(directory.join("rdp-diagnostic.log"))?;
    let info = file.metadata()?;
    if !info.is_file()
        || info.uid() != uid
        || info.nlink() != 1
        || info.permissions().mode() & 0o077 != 0
    {
        return Err(std::io::Error::other("Private diagnostic file required"));
    }
    file.lock()?;
    if file.metadata()?.len() >= 128 * 1024 {
        file.set_len(0)?;
    }
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    if let Some(code) = code {
        writeln!(
            file,
            "{timestamp} pid={} {event} code={code}",
            std::process::id()
        )
    } else {
        writeln!(file, "{timestamp} pid={} {event}", std::process::id())
    }
}

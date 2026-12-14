//! Client graphique RDP externe, secret transmis sur pipe.
use crate::{credentials::Secret, profiles::SessionProfile};
#[cfg(target_os = "linux")]
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicI32, Ordering},
};
use std::{
    io::{BufRead, BufReader, Read, Write},
    process::{Command, Stdio},
};
fn freerdp_output(binary: &str, argument: &str) -> Result<String, String> {
    use std::io::{Read, Seek, SeekFrom};
    let mut output = tempfile::tempfile().map_err(|_| "Vérification FreeRDP indisponible")?;
    let mut command = Command::new(binary);
    command
        .arg(argument)
        .stdin(Stdio::null())
        .stdout(
            output
                .try_clone()
                .map_err(|_| "Sortie FreeRDP indisponible")?,
        )
        .stderr(Stdio::null());
    for key in [
        "LD_LIBRARY_PATH",
        "LD_PRELOAD",
        "DYLD_INSERT_LIBRARIES",
        "DYLD_LIBRARY_PATH",
        "DYLD_FALLBACK_LIBRARY_PATH",
        "GIO_MODULE_DIR",
        "GTK_PATH",
        "GDK_PIXBUF_MODULE_FILE",
    ] {
        command.env_remove(key);
    }
    let mut child = command.spawn().map_err(|_| "Client FreeRDP introuvable")?;
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) => {}
            Err(_) => {
                let _ = child.kill();
                let _ = child.wait();
                return Err("Vérification FreeRDP interrompue".into());
            }
        }
        if std::time::Instant::now() > deadline
            || output.metadata().map(|m| m.len() > 8192).unwrap_or(true)
        {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Vérification FreeRDP limitée à 3 secondes".into());
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    output
        .seek(SeekFrom::Start(0))
        .map_err(|_| "Sortie FreeRDP illisible")?;
    let mut version = String::new();
    output
        .take(8193)
        .read_to_string(&mut version)
        .map_err(|_| "Version FreeRDP invalide")?;
    if !status.success() {
        return Err("FreeRDP n’a pas répondu à la demande locale".into());
    }
    Ok(version)
}

fn verify_freerdp_three(binary: &str) -> Result<(), String> {
    if !freerdp_output(binary, "/version")?.contains("FreeRDP version 3.") {
        return Err("FreeRDP 3 est requis pour cette connexion".into());
    }
    Ok(())
}

pub fn rdp_monitors() -> Result<Vec<(u16, String)>, String> {
    let binary = crate::profiles::freerdp_binary();
    let output = freerdp_output(binary, "/list:monitor")
        .or_else(|_| freerdp_output(binary, "/monitor-list"))?;
    let monitors: Vec<_> = output
        .lines()
        .filter_map(|line| {
            let (_, tail) = line.split_once('[')?;
            let (id, _) = tail.split_once(']')?;
            let id = id.trim().parse::<u16>().ok().filter(|id| *id <= 15)?;
            Some((
                id,
                line.trim()
                    .chars()
                    .filter(|c| !c.is_control())
                    .take(160)
                    .collect(),
            ))
        })
        .take(16)
        .collect();
    if monitors.is_empty() {
        return Err("FreeRDP n’a retourné aucun écran utilisable".into());
    }
    Ok(monitors)
}
pub use rustremote_core::rdp_clipboard::ClipboardEvent;
use rustremote_core::rdp_clipboard::{self, clipboard_event};

#[derive(Default)]
struct ClipboardActivity {
    events: std::sync::Mutex<Option<(u64, ClipboardEvent)>>,
}

impl ClipboardActivity {
    fn record(&self, event: ClipboardEvent) {
        if let Ok(mut last) = self.events.lock() {
            if last.is_none_or(|(_, previous)| previous != event) {
                crate::rdp_log::event(match event {
                    ClipboardEvent::Ready => "clipboard_channel_ready",
                    ClipboardEvent::CopyRequested => "clipboard_copy_requested",
                    ClipboardEvent::FileRequested => "clipboard_file_requested",
                    ClipboardEvent::Refused => "clipboard_transfer_refused",
                });
            }
            let count = last.map_or(1, |(count, _)| count.saturating_add(1));
            *last = Some((count, event));
        }
    }
}

#[derive(Clone)]
pub struct Client(Arc<Inner>);
struct Inner {
    #[cfg(target_os = "linux")]
    pidfd: OwnedFd,
    #[cfg(target_os = "macos")]
    child: Arc<std::sync::Mutex<std::process::Child>>,
    alive: Arc<AtomicBool>,
    exit: Arc<AtomicI32>,
    nla_error: Arc<AtomicBool>,
    clipboard: Option<Arc<ClipboardActivity>>,
    shared_directory: Option<std::path::PathBuf>,
}
impl Client {
    pub fn spawn(profile: &SessionProfile, password: Secret) -> Result<Self, String> {
        rdp_clipboard::validate_freerdp_password(&password)?;
        let crate::profiles::ProtocolOptions::Rdp {
            clipboard,
            settings,
            ..
        } = &profile.options
        else {
            return Err("Le client externe attend un profil RDP".into());
        };
        settings.validate_shared_directory()?;
        let shared_directory = settings
            .shared_directory
            .as_deref()
            .map(std::path::PathBuf::from);
        let clipboard = clipboard.then(|| Arc::new(ClipboardActivity::default()));
        let (binary, args) = profile.command()?;
        crate::rdp_log::event("freerdp_start");
        if cfg!(target_os = "macos") || binary == "/usr/bin/xfreerdp" {
            verify_freerdp_three(binary)?;
        }
        let mut command = Command::new(binary);
        #[cfg(target_os = "macos")]
        command.args(["-sdl-connection-dialog", "+force-console-callbacks"]);
        if clipboard.is_some() {
            command.arg(rdp_clipboard::LOG_FILTER);
        }
        command
            .args(args)
            .stdin(Stdio::piped())
            .stdout(if clipboard.is_some() {
                Stdio::piped()
            } else {
                Stdio::null()
            })
            .stderr(Stdio::piped());
        for key in [
            "LD_LIBRARY_PATH",
            "LD_PRELOAD",
            "DYLD_INSERT_LIBRARIES",
            "DYLD_LIBRARY_PATH",
            "DYLD_FALLBACK_LIBRARY_PATH",
            "GDK_PIXBUF_MODULE_FILE",
            "GIO_MODULE_DIR",
            "GTK_PATH",
            "SSLKEYLOGFILE",
            "WLOG_FILTER",
            "WLOG_LEVEL",
            "WLOG_APPENDER",
            "WLOG_FILEAPPENDER_OUTPUT_FILE_PATH",
            "WLOG_FILEAPPENDER_OUTPUT_FILE_NAME",
            "SSH_ASKPASS",
            "SSH_ASKPASS_REQUIRE",
            "RUSTREMOTE_ASKPASS_SOCKET",
            "VNC_VIA_CMD",
        ] {
            command.env_remove(key);
        }
        let mut child = command.spawn().map_err(|_| {
            crate::rdp_log::event("freerdp_spawn_failed");
            "Le client RDP n’a pas pu être lancé"
        })?;
        let (diagnostic, received) = std::sync::mpsc::sync_channel(1);
        if let Some(stderr) = child.stderr.take() {
            let clipboard = clipboard.clone();
            std::thread::spawn(move || {
                let saw_nla = read_client_log(stderr, crate::rdp_log::event, |event| {
                    if let Some(clipboard) = &clipboard {
                        clipboard.record(event);
                    }
                });
                let _ = diagnostic.send(saw_nla);
            });
        }
        if let (Some(stdout), Some(clipboard)) = (child.stdout.take(), clipboard.clone()) {
            std::thread::spawn(move || {
                read_client_log(stdout, |_| {}, |event| clipboard.record(event));
            });
        }
        #[cfg(target_os = "linux")]
        let pidfd = {
            let fd = unsafe { libc::syscall(libc::SYS_pidfd_open, child.id(), 0) };
            if fd < 0 {
                let _ = child.kill();
                let _ = child.wait();
                return Err("Suivi sécurisé du client RDP indisponible".into());
            }
            unsafe { OwnedFd::from_raw_fd(fd as i32) }
        };
        let result = child
            .stdin
            .take()
            .ok_or_else(|| std::io::Error::other("pipe absent"))
            .and_then(|mut input| {
                input.write_all(password.as_bytes())?;
                input.write_all(b"\n")
            });
        if result.is_err() {
            crate::rdp_log::event("password_pipe_failed");
            let _ = child.kill();
            let _ = child.wait();
            return Err("Transmission du mot de passe RDP impossible".into());
        }
        crate::rdp_log::event("password_pipe_ok");
        let alive = Arc::new(AtomicBool::new(true));
        let state = alive.clone();
        let exit = Arc::new(AtomicI32::new(-1000));
        let result = exit.clone();
        let nla_error = Arc::new(AtomicBool::new(false));
        let classified = nla_error.clone();
        #[cfg(target_os = "macos")]
        let monitored = Arc::new(std::sync::Mutex::new(child));
        #[cfg(target_os = "macos")]
        let child = monitored.clone();
        std::thread::spawn(move || {
            #[cfg(target_os = "linux")]
            let code = child.wait().ok().and_then(|s| s.code()).unwrap_or(-1);
            #[cfg(target_os = "macos")]
            let code = wait_for_client(&child);
            crate::rdp_log::exit(code);
            let saw_nla = received
                .recv_timeout(std::time::Duration::from_millis(100))
                .unwrap_or(false);
            classified.store(saw_nla, Ordering::Relaxed);
            result.store(code, Ordering::Release);
            state.store(false, Ordering::Release);
        });
        Ok(Self(Arc::new(Inner {
            #[cfg(target_os = "linux")]
            pidfd,
            #[cfg(target_os = "macos")]
            child: monitored,
            alive,
            exit,
            nla_error,
            clipboard,
            shared_directory,
        })))
    }
    pub fn active(&self) -> bool {
        self.0.alive.load(Ordering::Relaxed)
    }
    pub fn same_instance(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
    pub fn exit_code(&self) -> Option<i32> {
        let code = self.0.exit.load(Ordering::Acquire);
        (code != -1000).then_some(code)
    }
    pub fn reported_nla_error(&self) -> bool {
        self.0.nla_error.load(Ordering::Relaxed)
    }
    pub fn clipboard_enabled(&self) -> bool {
        self.0.clipboard.is_some()
    }
    pub fn clipboard_activity(&self) -> Option<(u64, ClipboardEvent)> {
        *self.0.clipboard.as_ref()?.events.lock().ok()?
    }
    pub fn shared_directory(&self) -> Option<&std::path::Path> {
        self.0.shared_directory.as_deref()
    }
    pub fn disconnect(&self) {
        #[cfg(target_os = "macos")]
        stop_client(&self.0.child);
        #[cfg(target_os = "linux")]
        if self.active() {
            unsafe {
                libc::syscall(
                    libc::SYS_pidfd_send_signal,
                    self.0.pidfd.as_raw_fd(),
                    libc::SIGTERM,
                    std::ptr::null::<libc::siginfo_t>(),
                    0,
                );
            }
        }
    }
}

// Keep only a classification. FreeRDP output can contain connection details.
fn read_client_log(
    stderr: impl Read,
    mut report: impl FnMut(&'static str),
    mut clipboard: impl FnMut(ClipboardEvent),
) -> bool {
    let mut stderr = BufReader::new(stderr);
    let mut line = Vec::with_capacity(1024);
    let mut seen = false;
    loop {
        line.clear();
        match (&mut stderr).take(1024).read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => return seen,
            Ok(_) => {}
        }
        let complete = line.ends_with(b"\n");
        if let Ok(line) = std::str::from_utf8(&line) {
            if let Some(event) = clipboard_event(line.trim_end()) {
                clipboard(event);
            }
            for (marker, event) in [
                ("ERRCONNECT_DNS_NAME_NOT_FOUND", "dns_name_not_found"),
                ("ERRCONNECT_TLS_CONNECT_FAILED", "tls_failed"),
                (
                    "ERRCONNECT_SECURITY_NEGO_CONNECT_FAILED",
                    "security_negotiation_failed",
                ),
                ("ERRCONNECT_AUTHENTICATION_FAILED", "authentication_failed"),
                ("ERRCONNECT_LOGON_FAILURE", "logon_rejected"),
                ("ERRCONNECT_KDC_UNREACHABLE", "kerberos_kdc_unreachable"),
                ("ERRCONNECT_WRONG_PASSWORD", "remote_password_rejected"),
                (
                    "certificate verify failed",
                    "certificate_verification_failed",
                ),
            ] {
                if line.contains(marker) {
                    report(event);
                }
            }
            let nla = line.contains("[ERROR][com.freerdp.core.nla]")
                && (line.contains("nla_recv() error:")
                    || line.contains("CredSSP peer changed protocol version"));
            if nla && !seen {
                report("credssp_nla_failed");
                seen = true;
            }
        }
        if !complete && stderr.skip_until(b'\n').is_err() {
            return seen;
        }
    }
}

#[cfg(target_os = "macos")]
fn wait_for_client(child: &std::sync::Mutex<std::process::Child>) -> i32 {
    loop {
        let status = child
            .lock()
            .ok()
            .and_then(|mut child| child.try_wait().ok());
        match status {
            Some(Some(status)) => return status.code().unwrap_or(-1),
            Some(None) => std::thread::sleep(std::time::Duration::from_millis(50)),
            None => return -1,
        }
    }
}

#[cfg(target_os = "macos")]
fn stop_client(child: &std::sync::Mutex<std::process::Child>) {
    // Serializing kill with try_wait keeps the child's PID reserved until reaped.
    if let Ok(mut child) = child.lock()
        && matches!(child.try_wait(), Ok(None))
    {
        let _ = child.kill();
    }
}

impl Drop for Inner {
    fn drop(&mut self) {
        #[cfg(target_os = "macos")]
        stop_client(&self.child);
        #[cfg(target_os = "linux")]
        if self.alive.load(Ordering::Relaxed) {
            unsafe {
                libc::syscall(
                    libc::SYS_pidfd_send_signal,
                    self.pidfd.as_raw_fd(),
                    libc::SIGTERM,
                    std::ptr::null::<libc::siginfo_t>(),
                    0,
                );
            }
        }
    }
}

/// macOS: SSH tunnel (strict host key, agent/key only), then the system
/// Screen Sharing app on the forwarded loopback port. Blocking: run on a worker.
/// The macOS account password is asked by Screen Sharing, never by RustRemote.
#[cfg(target_os = "macos")]
pub fn screen_sharing(profile: &SessionProfile) -> Result<(), String> {
    let port = std::net::TcpListener::bind(("127.0.0.1", 0))
        .and_then(|listener| listener.local_addr())
        .map(|address| address.port())
        .map_err(|_| "Port local indisponible")?;
    let (args, url) = profile.screen_sharing(port)?;
    // `ssh -f` returns only once the forward is bound (or failed): no polling.
    // The backgrounded tunnel ends by itself with the viewer connection, or
    // after the remote `sleep` if nothing connects.
    let status = crate::ssh_route::command()
        .args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .status()
        .map_err(|_| "OpenSSH (/usr/bin/ssh) introuvable")?;
    if !status.success() {
        return Err(format!(
            "Tunnel SSH refusé (code {}). Requis : clé SSH via l’agent et empreinte \
             d’hôte déjà approuvée — ouvrez d’abord une session SSH vers ce Mac.",
            status.code().unwrap_or(-1)
        ));
    }
    let opened = Command::new("/usr/bin/open")
        .arg(&url)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
    if !opened.is_ok_and(|status| status.success()) {
        return Err("Partage d’écran macOS impossible à ouvrir.".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn classifies_nla_error_without_using_unrelated_free_rdp_output() {
        let mut events = Vec::new();
        assert!(read_client_log(
            &b"[12:00:00] [1:2] [ERROR][com.freerdp.core.nla] - nla_recv() error: -1\n"[..],
            |event| events.push(event),
            |_| {},
        ));
        assert!(!read_client_log(
            &b"[ERROR][com.freerdp.core] - ERRCONNECT_DNS_NAME_NOT_FOUND\n"[..],
            |event| events.push(event),
            |_| {},
        ));
        assert_eq!(events, ["credssp_nla_failed", "dns_name_not_found"]);
        let mut output = vec![b'x'; 2000];
        output.extend_from_slice(
            b"\n[ERROR][com.freerdp.core.nla] - CredSSP peer changed protocol version\n",
        );
        assert!(read_client_log(output.as_slice(), |_| {}, |_| {}));
    }

    #[test]
    fn distinguishes_clipboard_request_and_rejection() {
        let log = b"[DEBUG][com.freerdp.channels.cliprdr.client] - MonitorReady\n[DEBUG][com.freerdp.channels.cliprdr.client] - FileContentsRequest\n[WARN][com.freerdp.client.sdl.cliprdr] - File clipboard failed to update\n";
        let mut events = Vec::new();
        assert!(!read_client_log(
            &log[..],
            |_| {},
            |event| events.push(event)
        ));
        assert_eq!(
            events,
            vec![
                ClipboardEvent::Ready,
                ClipboardEvent::FileRequested,
                ClipboardEvent::Refused
            ]
        );
    }

    #[test]
    fn freerdp_fallback_requires_major_three_before_connecting() {
        use std::os::unix::fs::PermissionsExt;
        let root = tempfile::tempdir().unwrap();
        let exe = root.path().join("version-client");
        for (version, accepted) in [("3.32.0", true), ("2.11.0", false)] {
            std::fs::write(
                &exe,
                format!("#!/bin/sh\nprintf 'This is FreeRDP version {version}\\n'\n"),
            )
            .unwrap();
            std::fs::set_permissions(&exe, std::fs::Permissions::from_mode(0o700)).unwrap();
            assert_eq!(
                verify_freerdp_three(exe.to_str().unwrap()).is_ok(),
                accepted
            );
        }
    }
}

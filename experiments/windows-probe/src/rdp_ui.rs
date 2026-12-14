use gtk::prelude::*;
use rustremote_core::{
    profiles::{ProtocolOptions, SessionProfile},
    rdp_clipboard::ClipboardEvent,
};
use std::rc::Rc;
use zeroize::Zeroizing;

pub fn options(
    parent: &gtk::ApplicationWindow,
    profile: SessionProfile,
    save: impl Fn(SessionProfile) + 'static,
) {
    let ProtocolOptions::Rdp {
        width,
        height,
        fullscreen,
        clipboard,
        clipboard_files,
        settings,
        ..
    } = &profile.options
    else {
        return;
    };
    let dialog = gtk::Dialog::builder()
        .transient_for(parent)
        .destroy_with_parent(true)
        .modal(true)
        .title("RDP options")
        .default_width(560)
        .default_height(600)
        .build();
    let form = gtk::Box::new(gtk::Orientation::Vertical, 10);
    let size = gtk::DropDown::from_strings(&[
        "Fixed resolution",
        "Automatic resize",
        "Scale locally without changing remote resolution",
    ]);
    size.set_selected(settings.size_mode.into());
    let audio = gtk::DropDown::from_strings(&[
        "Play on this computer",
        "Play on remote computer",
        "No sound",
    ]);
    audio.set_selected(settings.audio_mode.into());
    audio.set_widget_name("rdp-audio");
    let w = gtk::SpinButton::with_range(640.0, 8192.0, 1.0);
    w.set_value(f64::from(*width));
    let h = gtk::SpinButton::with_range(480.0, 8192.0, 1.0);
    h.set_value(f64::from(*height));
    for (name, widget) in [
        ("Display mode", size.upcast_ref::<gtk::Widget>()),
        ("Width", w.upcast_ref()),
        ("Height", h.upcast_ref()),
        ("Remote audio", audio.upcast_ref()),
    ] {
        form.append(&gtk::Label::new(Some(name)));
        form.append(widget);
    }
    let full = gtk::CheckButton::with_label("Full screen");
    full.set_active(*fullscreen);
    let multi = gtk::CheckButton::with_label("Use multiple monitors");
    multi.set_active(settings.multi_monitor);
    let monitors = gtk::Entry::new();
    monitors.set_widget_name("rdp-monitors");
    monitors.set_placeholder_text(Some("One screen ID, or several with multi-monitor enabled"));
    monitors.set_text(
        &settings
            .monitors
            .iter()
            .map(u16::to_string)
            .collect::<Vec<_>>()
            .join(","),
    );
    let clip = gtk::DropDown::from_strings(&["Disabled", "Text only", "Text and files"]);
    clip.set_widget_name("rdp-clipboard");
    clip.set_selected(u32::from(*clipboard) + u32::from(*clipboard_files));
    let mic = gtk::CheckButton::with_label("Redirect microphone");
    mic.set_active(settings.microphone);
    let printers = gtk::CheckButton::with_label("Redirect local printers");
    printers.set_active(settings.printers);
    form.append(&gtk::Label::new(Some("Clipboard")));
    form.append(&clip);
    for check in [&full, &multi, &mic, &printers] {
        form.append(check);
    }
    form.append(&monitors);
    let capture = gtk::CheckButton::with_label("Capture keyboard in FreeRDP");
    capture.set_active(settings.capture_keyboard);
    form.append(&capture);
    let reconnect = gtk::CheckButton::with_label("Reconnect after RDP transport loss (3 attempts)");
    reconnect.set_active(settings.auto_reconnect);
    form.append(&reconnect);
    let share = gtk::Entry::new();
    share.set_placeholder_text(Some("Optional local folder"));
    share.set_text(settings.shared_directory.as_deref().unwrap_or_default());
    form.append(&share);
    let choose = gtk::Button::with_label("Choose shared folder…");
    let target = share.clone();
    choose.connect_clicked(move |button| {
        let parent = button
            .root()
            .and_then(|root| root.downcast::<gtk::Window>().ok());
        let picker = gtk::FileChooserNative::new(
            Some("Choose shared folder"),
            parent.as_ref(),
            gtk::FileChooserAction::SelectFolder,
            None,
            None,
        );
        let target = target.clone();
        picker.connect_response(move |picker, response| {
            if response == gtk::ResponseType::Accept
                && let Some(path) = picker.file().and_then(|file| file.path())
                && let Some(path) = path.to_str()
            {
                target.set_text(path);
            }
            picker.destroy();
        });
        picker.show();
    });
    form.append(&choose);
    let note = gtk::Label::new(Some(
        "NLA and certificate checks are required. The bundled client supports text-only clipboard and certificate fingerprints. Use a dedicated folder. The remote server can read and modify it. Clear the path to turn off sharing. Move or resize the FreeRDP window using its title bar or edges.",
    ));
    note.set_wrap(true);
    form.append(&note);
    let status = gtk::Label::new(None);
    status.set_wrap(true);
    form.append(&status);
    dialog.content_area().append(
        &gtk::ScrolledWindow::builder()
            .vexpand(true)
            .child(&form)
            .build(),
    );
    dialog.add_button("Cancel", gtk::ResponseType::Cancel);
    dialog.add_button("Save options", gtk::ResponseType::Ok);
    dialog.connect_response(move |dialog, response| {
        if response != gtk::ResponseType::Ok {
            gtk::prelude::GtkWindowExt::set_focus(dialog, None::<&gtk::Widget>);
            dialog.close();
            return;
        }
        let monitor_ids = if monitors.text().trim().is_empty() {
            Ok(Vec::new())
        } else {
            monitors
                .text()
                .split(',')
                .map(|value| value.trim().parse::<u16>())
                .collect::<Result<Vec<_>, _>>()
        };
        let Ok(ids) = monitor_ids else {
            status.set_text("Enter numeric monitor IDs separated by commas");
            return;
        };
        let mut profile = profile.clone();
        if let ProtocolOptions::Rdp {
            width,
            height,
            fullscreen,
            clipboard,
            clipboard_files,
            settings,
            ..
        } = &mut profile.options
        {
            *width = w.value_as_int() as u16;
            *height = h.value_as_int() as u16;
            *fullscreen = full.is_active();
            *clipboard = matches!(clip.selected(), 1 | 2);
            *clipboard_files = clip.selected() == 2;
            settings.size_mode = size.selected() as u8;
            settings.audio_mode = audio.selected() as u8;
            settings.multi_monitor = multi.is_active();
            settings.monitors = ids;
            settings.microphone = mic.is_active();
            settings.printers = printers.is_active();
            settings.capture_keyboard = capture.is_active();
            settings.auto_reconnect = reconnect.is_active();
            settings.shared_directory =
                (!share.text().is_empty()).then(|| share.text().to_string());
        }
        match profile.validate() {
            Ok(()) => {
                gtk::prelude::GtkWindowExt::set_focus(dialog, None::<&gtk::Widget>);
                save(profile);
                dialog.close();
            }
            Err(error) => status.set_text(&error),
        }
    });
    dialog.present();
}

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Start {
    Saved,
    ConfirmSharing,
    AskPassword,
    Native,
}

fn start_mode(profile: &SessionProfile, bundled: bool) -> Result<Start, String> {
    profile.freerdp_arguments()?;
    if !bundled {
        crate::rdp::configuration(profile)?;
        return Ok(Start::Native);
    }
    if profile.credential_ref.is_none() {
        return Ok(Start::AskPassword);
    }
    if let ProtocolOptions::Rdp {
        clipboard_files,
        settings,
        ..
    } = &profile.options
        && (*clipboard_files
            || settings.microphone
            || settings.printers
            || settings.shared_directory.is_some())
    {
        return Ok(Start::ConfirmSharing);
    }
    Ok(Start::Saved)
}

pub fn open(parent: &gtk::ApplicationWindow, profile: SessionProfile) -> Result<(), String> {
    if !cfg!(windows) {
        return Err("This RDP client requires Windows".into());
    }
    #[cfg(windows)]
    let bundled = crate::rdp::freerdp_binary().is_some();
    #[cfg(not(windows))]
    let bundled = false;
    let mode = start_mode(&profile, bundled)?;
    let app = parent.application().ok_or("Application unavailable")?;
    if app.windows().len() >= 18 {
        return Err("Close an existing session first".into());
    }
    let clipboard_state = if bundled
        && matches!(
            &profile.options,
            ProtocolOptions::Rdp {
                clipboard: true,
                ..
            }
        ) {
        Some(std::sync::Arc::new(std::sync::Mutex::new(
            None::<ClipboardEvent>,
        )))
    } else {
        None
    };
    let body = gtk::Box::new(gtk::Orientation::Vertical, 12);
    body.set_margin_top(16);
    body.set_margin_bottom(16);
    body.set_margin_start(16);
    body.set_margin_end(16);
    if let ProtocolOptions::Rdp {
        domain,
        clipboard,
        clipboard_files,
        settings,
        ..
    } = &profile.options
    {
        let destination = gtk::Label::new(Some(&format!(
            "Target: {} / port {}\nAccount: {} · Domain: {}",
            profile.host, profile.port, profile.username, domain
        )));
        destination.set_wrap(true);
        destination.set_selectable(true);
        body.append(&destination);
        let mut shared = Vec::new();
        if *clipboard {
            shared.push(if *clipboard_files {
                "clipboard (text and files)"
            } else {
                "clipboard (text only)"
            });
        }
        if settings.microphone {
            shared.push("microphone");
        }
        if settings.printers {
            shared.push("printers");
        }
        if let Some(path) = &settings.shared_directory {
            body.append(&crate::rdp_transfer_ui::panel(
                std::path::PathBuf::from(path),
                transfer_text,
            ));
            let label = gtk::Label::new(Some(&format!("Local folder (read/write): {path}")));
            label.set_wrap(true);
            label.set_selectable(true);
            body.append(&label);
            let folder = gtk::gio::File::for_path(path);
            let open = gtk::Button::with_label("Open shared folder");
            let label = label.downgrade();
            open.connect_clicked(move |_| {
                if gtk::gio::AppInfo::launch_default_for_uri(
                    &folder.uri(),
                    gtk::gio::AppLaunchContext::NONE,
                )
                .is_err()
                    && let Some(label) = label.upgrade()
                {
                    label.set_text("Cannot open the local shared folder.");
                }
            });
            body.append(&open);
        }
        if !shared.is_empty() {
            let label = gtk::Label::new(Some(&format!("Sharing: {}", shared.join(", "))));
            label.set_wrap(true);
            body.append(&label);
        }
    }
    let status = gtk::Label::new(Some(match mode {
        Start::Native => {
            "The bundled client is missing. Windows Remote Desktop may fail during CredSSP. Check the destination before continuing."
        }
        Start::AskPassword => "Enter the password for this session. It will not be saved.",
        Start::ConfirmSharing => "Check the shared resources before connecting.",
        Start::Saved => "Connecting…",
    }));
    status.set_wrap(true);
    body.append(&status);
    if let Some(activity) = clipboard_state.clone() {
        let clipboard_status = gtk::Label::new(Some(
            "Paste at the destination to start a clipboard transfer.",
        ));
        clipboard_status.set_wrap(true);
        body.append(&clipboard_status);
        let widget = clipboard_status.downgrade();
        gtk::glib::timeout_add_local(std::time::Duration::from_millis(450), move || {
            let Some(label) = widget.upgrade() else {
                return gtk::glib::ControlFlow::Break;
            };
            let event = activity.lock().ok().and_then(|current| *current);
            let message = match event {
                None => "Paste at the destination to start a clipboard transfer.",
                Some(ClipboardEvent::Ready) => {
                    "RDP clipboard channel ready. Paste at the destination."
                }
                Some(ClipboardEvent::CopyRequested) => "Clipboard data requested.",
                Some(ClipboardEvent::FileRequested) => {
                    "File transfer requested. Check the destination."
                }
                Some(ClipboardEvent::Refused) => {
                    "FreeRDP reported a clipboard error. Use the shared folder if available."
                }
            };
            if label.text() != message {
                label.set_text(message);
            }
            gtk::glib::ControlFlow::Continue
        });
    }
    let password = gtk::PasswordEntry::new();
    password.set_visible(mode == Start::AskPassword);
    body.append(&password);
    let start = gtk::Button::with_label(if mode == Start::Native {
        "Open Windows Remote Desktop"
    } else {
        "Connect"
    });
    if mode == Start::AskPassword {
        let button = start.downgrade();
        password.connect_activate(move |_| {
            if let Some(button) = button.upgrade() {
                button.emit_clicked();
            }
        });
    }
    body.append(&start);
    let window = gtk::ApplicationWindow::builder()
        .application(&app)
        .transient_for(parent)
        .title(format!("RDP — {}", profile.name))
        .default_width(560)
        .default_height(240)
        .child(&body)
        .build();
    let (stop, rx) = std::sync::mpsc::channel();
    let rx = Rc::new(std::cell::RefCell::new(Some(rx)));
    let weak = status.downgrade();
    start.connect_clicked(move |button| {
        let session_password =
            (mode == Start::AskPassword).then(|| Zeroizing::new(password.text().to_string()));
        if session_password.as_ref().is_some_and(|s| s.is_empty()) {
            password.grab_focus();
            return;
        }
        let Some(receiver) = rx.borrow_mut().take() else {
            return;
        };
        password.set_text("");
        button.grab_focus();
        password.set_visible(false);
        button.set_sensitive(false);
        if let Some(status) = weak.upgrade() {
            status.set_text(if bundled {
                "Opening secure RDP session… Close this window to disconnect."
            } else {
                "Opening Windows Remote Desktop. Check its security dialogs and destination."
            });
        }
        let profile = profile.clone();
        let clipboard = clipboard_state.clone();
        let weak = weak.clone();
        crate::profile_ui::worker(
            move || {
                #[cfg(windows)]
                {
                    if bundled {
                        crate::rdp::launch_freerdp(profile, receiver, session_password, clipboard)
                    } else {
                        crate::rdp::launch(profile, receiver)
                    }
                }
                #[cfg(not(windows))]
                {
                    let _ = (profile, receiver, session_password, clipboard);
                    Err("This RDP client requires Windows".into())
                }
            },
            move |result| {
                if let Some(status) = weak.upgrade() {
                    status.set_text(match &result {
                        Ok(()) => "RDP client closed",
                        Err(error) => error,
                    });
                }
            },
        );
    });
    window.connect_close_request(move |_| {
        let _ = stop.send(());
        gtk::glib::Propagation::Proceed
    });
    window.present();
    if mode == Start::Saved {
        start.emit_clicked();
    }
    Ok(())
}

fn transfer_text(value: &str) -> String {
    include_str!("../../../assets/locales/en.tsv")
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .find_map(|(fr, en)| (fr == value).then_some(en))
        .unwrap_or(value)
        .to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rdp_mode_respects_credentials_sharing_and_trust() {
        let mut profile: SessionProfile = serde_json::from_value(serde_json::json!({
            "name":"RDP", "host":"127.0.0.1", "port":3389, "username":"user", "favorite":false,
            "options":{"protocol":"Rdp","domain":"","width":1280,"height":720,
                "fullscreen":false, "clipboard":true, "clipboard_files":false}
        }))
        .unwrap();
        assert_eq!(start_mode(&profile, true), Ok(Start::AskPassword));
        assert!(start_mode(&profile, false).is_err());
        profile.credential_ref = Some("e0a306ec-71ee-44d0-bc89-dcf7f657135a".into());
        assert_eq!(start_mode(&profile, true), Ok(Start::Saved));
        if let ProtocolOptions::Rdp {
            clipboard_files, ..
        } = &mut profile.options
        {
            *clipboard_files = true;
        }
        assert_eq!(start_mode(&profile, true), Ok(Start::ConfirmSharing));
        assert_eq!(start_mode(&profile, false), Ok(Start::Native));
        if let ProtocolOptions::Rdp { settings, .. } = &mut profile.options {
            settings.certificate_sha256 = Some("a".repeat(64));
        }
        assert!(start_mode(&profile, false).is_err());
        profile.simulation = true;
        assert!(start_mode(&profile, true).is_err());
    }
}

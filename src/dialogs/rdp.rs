use super::*;
use crate::profiles::RdpSettings;

pub(super) struct RdpForm {
    pub widget: gtk::Notebook,
    domain: gtk::Entry,
    width: gtk::Entry,
    height: gtk::Entry,
    monitors: gtk::Entry,
    pin: gtk::Entry,
    size_mode: gtk::DropDown,
    audio: gtk::DropDown,
    fullscreen: gtk::ToggleButton,
    multi: gtk::ToggleButton,
    microphone: gtk::ToggleButton,
    printers: gtk::ToggleButton,
    share: gtk::Entry,
    capture: gtk::ToggleButton,
    reconnect: gtk::ToggleButton,
    clipboard: gtk::ToggleButton,
    files: gtk::ToggleButton,
}
impl RdpForm {
    pub fn new(original: Option<&SessionProfile>, domain: &gtk::Entry) -> Self {
        fn field(grid: &gtk::Grid, row: i32, name: &str, value: &str) -> gtk::Entry {
            let label = gtk::Label::new(Some(name));
            label.set_xalign(0.0);
            label.set_wrap(true);
            label.set_max_width_chars(22);
            grid.attach(&label, 0, row, 1, 1);
            let entry = gtk::Entry::new();
            entry.set_width_chars(12);
            entry.set_text(value);
            entry.set_hexpand(true);
            entry.set_max_length(256);
            entry.update_property(&[gtk::accessible::Property::Label(name)]);
            grid.attach(&entry, 1, row, 1, 1);
            entry
        }
        fn grid() -> gtk::Grid {
            let g = gtk::Grid::new();
            g.set_row_spacing(10);
            g.set_column_spacing(12);
            g.set_margin_top(12);
            g.set_margin_bottom(12);
            g
        }
        let widget = gtk::Notebook::new();
        widget.set_scrollable(true);
        let display = grid();
        let width = field(&display, 0, "Largeur", "1280");
        let height = field(&display, 1, "Hauteur", "720");
        let size_mode = crate::i18n::dropdown(&[
            "Taille fixe",
            "Automatique (résolution dynamique)",
            "Adapter l’image sans changer la résolution",
        ]);
        size_mode.set_selected(2);
        size_mode.update_property(&[gtk::accessible::Property::Label(&crate::i18n::text(
            "Taille RDP",
        ))]);
        display.attach(&size_mode, 0, 2, 2, 1);
        let fullscreen = gtk::ToggleButton::with_label("Plein écran");
        display.attach(&fullscreen, 0, 3, 2, 1);
        let multi = gtk::ToggleButton::with_label("Multi-écrans (plein écran)");
        display.attach(&multi, 0, 4, 2, 1);
        let monitors = field(&display, 5, "Écrans FreeRDP", "");
        monitors.set_placeholder_text(Some("Vide : écran courant ou tous en multi-écrans"));
        let find_monitor = gtk::Button::with_label("Choisir un écran RDP…");
        let monitor_entry = monitors.clone();
        let full = fullscreen.clone();
        let multi_screen = multi.clone();
        find_monitor.connect_clicked(move |button| {
            let Some(parent) = button
                .root()
                .and_then(|root| root.downcast::<gtk::Window>().ok())
            else {
                return;
            };
            let button = button.clone();
            button.set_sensitive(false);
            let input = monitor_entry.clone();
            let full = full.clone();
            let multi_screen = multi_screen.clone();
            io(crate::external::rdp_monitors, move |result| {
                button.set_sensitive(true);
                if !parent.is_visible() {
                    return;
                }
                let dialog = gtk::Dialog::builder()
                    .transient_for(&parent)
                    .modal(true)
                    .destroy_with_parent(true)
                    .title(crate::i18n::text("Choisir un écran RDP…"))
                    .build();
                match result {
                    Ok(monitors) => {
                        for (id, description) in monitors {
                            let select = gtk::Button::with_label(&description);
                            let full = full.clone();
                            let multi_screen = multi_screen.clone();
                            let input = input.clone();
                            let dialog_weak = dialog.downgrade();
                            select.connect_clicked(move |_| {
                                multi_screen.set_active(false);
                                full.set_active(true);
                                input.set_text(&id.to_string());
                                if let Some(dialog) = dialog_weak.upgrade() {
                                    dialog.close();
                                }
                            });
                            dialog.content_area().append(&select);
                        }
                    }
                    Err(error) => dialog.content_area().append(&gtk::Label::new(Some(&error))),
                }
                dialog.add_button(&crate::i18n::text("Fermer"), gtk::ResponseType::Close);
                dialog.connect_response(|d, _| d.close());
                dialog.present();
            });
        });
        display.attach(&find_monitor, 0, 6, 2, 1);
        let capture = gtk::ToggleButton::with_label("Capturer le clavier dans FreeRDP");
        display.attach(&capture, 0, 7, 2, 1);
        let reconnect =
            gtk::ToggleButton::with_label("Reconnexion RDP après une coupure (3 essais)");
        display.attach(&reconnect, 0, 8, 2, 1);
        let hint = gtk::Label::new(Some(
            "Pour déplacer ou redimensionner la fenêtre sans renégocier la résolution distante, choisissez Adapter l’image. Le choix d’un écran démarre la session en plein écran.",
        ));
        hint.set_wrap(true);
        hint.set_max_width_chars(55);
        display.attach(&hint, 0, 9, 2, 1);
        widget.append_page(&display, Some(&gtk::Label::new(Some("Affichage RDP"))));
        let devices = gtk::Box::new(gtk::Orientation::Vertical, 10);
        devices.set_margin_top(12);
        devices.append(&gtk::Label::new(Some("Sortie audio :")));
        let audio = crate::i18n::dropdown(&["Sur ce poste", "Sur le serveur", "Désactivée"]);
        audio.set_selected(2);
        audio.update_property(&[gtk::accessible::Property::Label(&crate::i18n::text(
            "Audio RDP",
        ))]);
        devices.append(&audio);
        let microphone = gtk::ToggleButton::with_label("Partager le microphone local (opt-in)");
        devices.append(&microphone);
        let printers = gtk::ToggleButton::with_label("Rediriger les imprimantes locales (opt-in)");
        devices.append(&printers);
        let clipboard = gtk::ToggleButton::with_label("Partager le presse-papiers (opt-in)");
        devices.append(&clipboard);
        let files = gtk::ToggleButton::with_label("Copier fichiers/dossiers RDP (opt-in)");
        files.set_sensitive(false);
        devices.append(&files);
        let f = files.clone();
        clipboard.connect_toggled(move |b| {
            f.set_sensitive(b.is_active());
            if !b.is_active() {
                f.set_active(false);
            }
        });
        let share = gtk::Entry::new();
        share.set_placeholder_text(Some("Dossier RDP local (facultatif)"));
        devices.append(&share);
        let choose = gtk::Button::with_label("Choisir le dossier partagé…");
        let target = share.clone();
        choose.connect_clicked(move |button| {
            let parent = button
                .root()
                .and_then(|root| root.downcast::<gtk::Window>().ok());
            let picker = gtk::FileChooserNative::new(
                Some(&crate::i18n::text("Choisir le dossier partagé…")),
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
        devices.append(&choose);
        let sharing_note = gtk::Label::new(Some(
            "Utilisez un dossier dédié. Le serveur peut lire et modifier son contenu. Effacez le chemin pour désactiver le partage.",
        ));
        sharing_note.set_wrap(true);
        devices.append(&sharing_note);
        widget.append_page(&devices, Some(&gtk::Label::new(Some("Périphériques RDP"))));
        let security = grid();
        let domain = domain.clone();
        let pin = field(&security, 0, "Empreinte SHA256 du certificat", "");
        pin.set_placeholder_text(Some("Facultatif : 64 caractères hexadécimaux"));
        let note = gtk::Label::new(Some(
            "NLA requis. Sans empreinte, le certificat doit être validé par le système. Vérifiez une empreinte par un canal indépendant avant de l’enregistrer.",
        ));
        note.set_wrap(true);
        security.attach(&note, 0, 1, 2, 1);
        widget.append_page(&security, Some(&gtk::Label::new(Some("Sécurité RDP"))));
        // GTK 4.8 consults the root focus when switching pages. Wait until the
        // notebook is mapped; switching during construction has no GtkRoot yet.
        let first_map = std::cell::Cell::new(true);
        widget.connect_map(move |notebook| {
            if first_map.replace(false) {
                notebook.set_current_page(Some(2));
            }
        });
        let result = Self {
            widget,
            domain,
            width,
            height,
            monitors,
            pin,
            size_mode,
            audio,
            fullscreen,
            multi,
            microphone,
            printers,
            share,
            capture,
            reconnect,
            clipboard,
            files,
        };
        if let Some(SessionProfile {
            options:
                ProtocolOptions::Rdp {
                    domain,
                    width,
                    height,
                    fullscreen,
                    clipboard,
                    clipboard_files,
                    settings,
                },
            ..
        }) = original
        {
            result.domain.set_text(domain);
            result.width.set_text(&width.to_string());
            result.height.set_text(&height.to_string());
            result.fullscreen.set_active(*fullscreen);
            result.clipboard.set_active(*clipboard);
            result.files.set_active(*clipboard_files);
            result.size_mode.set_selected(settings.size_mode.into());
            result.multi.set_active(settings.multi_monitor);
            result.monitors.set_text(
                &settings
                    .monitors
                    .iter()
                    .map(u16::to_string)
                    .collect::<Vec<_>>()
                    .join(","),
            );
            result.audio.set_selected(settings.audio_mode.into());
            result.microphone.set_active(settings.microphone);
            result.printers.set_active(settings.printers);
            result
                .share
                .set_text(settings.shared_directory.as_deref().unwrap_or_default());
            result.capture.set_active(settings.capture_keyboard);
            result.reconnect.set_active(settings.auto_reconnect);
            if let Some(pin) = &settings.certificate_sha256 {
                result.pin.set_text(pin);
            }
        }
        result
    }
    pub fn options(&self) -> Result<ProtocolOptions, String> {
        let monitors = if !self.monitors.text().trim().is_empty() {
            self.monitors
                .text()
                .split(',')
                .map(|v| {
                    v.trim()
                        .parse::<u16>()
                        .map_err(|_| "Écrans invalides : utilisez par exemple 0,1.".to_string())
                })
                .collect::<Result<Vec<_>, _>>()?
        } else {
            Vec::new()
        };
        let pin: String = self
            .pin
            .text()
            .chars()
            .filter(|c| *c != ':' && !c.is_whitespace())
            .collect();
        let settings = RdpSettings {
            size_mode: self.size_mode.selected() as u8,
            multi_monitor: self.multi.is_active(),
            monitors,
            audio_mode: self.audio.selected() as u8,
            microphone: self.microphone.is_active(),
            printers: self.printers.is_active(),
            shared_directory: (!self.share.text().is_empty())
                .then(|| self.share.text().to_string()),
            capture_keyboard: self.capture.is_active(),
            auto_reconnect: self.reconnect.is_active(),
            certificate_sha256: if pin.is_empty() { None } else { Some(pin) },
        };
        settings.validate()?;
        Ok(ProtocolOptions::Rdp {
            domain: self.domain.text().to_string(),
            width: self.width.text().parse().unwrap_or(0),
            height: self.height.text().parse().unwrap_or(0),
            fullscreen: self.fullscreen.is_active(),
            clipboard: self.clipboard.is_active(),
            clipboard_files: self.files.is_active(),
            settings,
        })
    }
}

impl Controller {
    pub(super) fn rdp_transfers(&self, index: usize) {
        use crate::external::ClipboardEvent;
        let Some(profile) = self.0.profiles.borrow().get(index).cloned() else {
            return;
        };
        let Some(client) = self
            .0
            .external
            .borrow()
            .get(&profile.name)
            .filter(|c| c.active())
            .cloned()
        else {
            self.information(
                "Transferts RDP…",
                "Ouvrez une session RDP pour suivre ses transferts.",
            );
            return;
        };
        let window = self.window("Transferts RDP…", 500);
        let body = gtk::Box::new(gtk::Orientation::Vertical, 10);
        body.add_css_class("dialog-content");
        let instruction = gtk::Label::new(Some(
            "Copiez le fichier, puis collez-le dans le dossier de destination. Pour un transfert par dossier partagé, utilisez ce dossier côté local et le lecteur RustRemote sous Ce PC côté distant.",
        ));
        instruction.set_wrap(true);
        instruction.set_xalign(0.0);
        body.append(&instruction);
        #[cfg(target_os = "macos")]
        body.append(&application_zip_drop(&window, client.shared_directory()));
        let status = gtk::Label::new(None);
        status.set_wrap(true);
        status.set_xalign(0.0);
        body.append(&status);
        let update = |client: &crate::external::Client, status: &gtk::Label| {
            let message = if !client.active() {
                "Session RDP fermée."
            } else if !client.clipboard_enabled() {
                "Presse-papiers désactivé pour cette session."
            } else {
                match client.clipboard_activity() {
                    None => "En attente du canal presse-papiers RDP.",
                    Some((_, ClipboardEvent::Ready)) => {
                        "Presse-papiers prêt. Collez dans la destination pour lancer le transfert."
                    }
                    Some((_, ClipboardEvent::CopyRequested)) => {
                        "Demande de données du presse-papiers reçue."
                    }
                    Some((_, ClipboardEvent::FileRequested)) => {
                        "Échange de fichier demandé. Vérifiez le résultat dans le dossier de destination."
                    }
                    Some((_, ClipboardEvent::Refused)) => {
                        "FreeRDP signale un refus ou un échec du presse-papiers. Utilisez le dossier partagé si disponible."
                    }
                }
            };
            let message = crate::i18n::text(message);
            if status.text() != message {
                status.set_text(&message);
            }
        };
        update(&client, &status);
        let mut monitor = None;
        if let Some(path) = client.shared_directory() {
            body.append(&crate::rdp_transfer_ui::panel(
                path.to_path_buf(),
                crate::i18n::text,
            ));
            let file = gtk::gio::File::for_path(path);
            let folder_status = gtk::Label::new(Some("Dossier partagé en attente d’activité."));
            folder_status.set_wrap(true);
            folder_status.set_xalign(0.0);
            body.append(&folder_status);
            if let Ok(watch) = file.monitor_directory(
                gtk::gio::FileMonitorFlags::WATCH_MOVES,
                gtk::gio::Cancellable::NONE,
            ) {
                let weak = folder_status.downgrade();
                watch.connect_changed(move |_, _, _, event| {
                    use gtk::gio::FileMonitorEvent::*;
                    if matches!(event, Created | Changed | MovedIn | ChangesDoneHint)
                        && let Some(status) = weak.upgrade()
                    {
                        status.set_text(&crate::i18n::text("Activité détectée dans le dossier partagé. Ouvrez-le pour voir les fichiers."));
                    }
                });
                monitor = Some(watch);
            } else {
                folder_status.set_text(&crate::i18n::text("Surveillance du dossier indisponible."));
            }
            let open = gtk::Button::with_label("Ouvrir le dossier partagé");
            open.connect_clicked(move |_| {
                if gtk::gio::AppInfo::launch_default_for_uri(
                    &file.uri(),
                    gtk::gio::AppLaunchContext::NONE,
                )
                .is_err()
                {
                    folder_status.set_text(&crate::i18n::text(
                        "Impossible d’ouvrir le dossier partagé.",
                    ));
                }
            });
            body.append(&open);
        }
        let weak = window.downgrade();
        let status = status.downgrade();
        gtk::glib::timeout_add_local(std::time::Duration::from_millis(450), move || {
            let Some(status) = status
                .upgrade()
                .filter(|_| weak.upgrade().is_some_and(|window| window.is_visible()))
            else {
                return gtk::glib::ControlFlow::Break;
            };
            update(&client, &status);
            if !client.active() {
                return gtk::glib::ControlFlow::Break;
            }
            let _ = &monitor;
            gtk::glib::ControlFlow::Continue
        });
        window.set_child(Some(&body));
        crate::i18n::present(&window);
    }
}

#[cfg(target_os = "macos")]
fn application_zip_drop(window: &gtk::Window, shared: Option<&std::path::Path>) -> gtk::Box {
    let area = gtk::Box::new(gtk::Orientation::Vertical, 6);
    let hint = gtk::Label::new(Some(
        "Déposez une application .app du Finder ici pour créer un ZIP transférable.",
    ));
    hint.set_wrap(true);
    area.append(&hint);
    let result = gtk::Label::new(None);
    result.set_wrap(true);
    area.append(&result);
    let drop = gtk::DropTarget::new(
        gtk::gdk::FileList::static_type(),
        gtk::gdk::DragAction::COPY,
    );
    let parent = window.downgrade();
    let shared = shared.map(gtk::gio::File::for_path);
    let busy = Rc::new(Cell::new(false));
    drop.connect_drop(move |_, value, _, _| {
        if busy.get() {
            return false;
        }
        let Ok(list) = value.get::<gtk::gdk::FileList>() else {
            return false;
        };
        let files = list.files();
        let Some(source) = files
            .first()
            .and_then(gtk::gio::File::path)
            .filter(|_| files.len() == 1)
        else {
            return false;
        };
        if !source
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("app"))
        {
            result.set_text(&crate::i18n::text("Déposez une seule application .app."));
            return false;
        }
        let Some(parent) = parent.upgrade() else {
            return false;
        };
        let chooser = gtk::FileChooserNative::new(
            Some(&crate::i18n::text("Enregistrer le ZIP de l’application")),
            Some(&parent),
            gtk::FileChooserAction::Save,
            None,
            None,
        );
        let _ = chooser.set_current_folder(shared.as_ref());
        if let Some(name) = source.file_name().and_then(|n| n.to_str()) {
            chooser.set_current_name(&format!("{name}.zip"));
        }
        let result = result.clone();
        let busy = busy.clone();
        busy.set(true);
        chooser.connect_response(move |chooser, response| {
            let path = (response == gtk::ResponseType::Accept)
                .then(|| chooser.file().and_then(|f| f.path()))
                .flatten();
            chooser.destroy();
            let Some(destination) = path else {
                busy.set(false);
                return;
            };
            let source = source.clone();
            let busy = busy.clone();
            let result = result.clone();
            result.set_text(&crate::i18n::text("Création du ZIP…"));
            io(
                move || archive_application(&source, &destination),
                move |outcome| {
                    busy.set(false);
                    result.set_text(&crate::i18n::text(match &outcome {
                        Ok(()) => {
                            "ZIP prêt. Copiez ce fichier ou récupérez-le via le dossier partagé."
                        }
                        Err(message) => message,
                    }));
                },
            );
        });
        chooser.show();
        true
    });
    area.add_controller(drop);
    area
}

#[cfg(target_os = "macos")]
fn archive_application(
    source: &std::path::Path,
    destination: &std::path::Path,
) -> Result<(), String> {
    use std::{
        fs,
        process::{Command, Stdio},
    };
    if !source
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("app"))
        || !source.symlink_metadata().is_ok_and(|m| m.is_dir())
        || !destination
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("zip"))
    {
        return Err("Indiquez une application .app et un fichier de destination .zip.".into());
    }
    let source = source
        .canonicalize()
        .map_err(|_| "Application inaccessible")?;
    let parent = destination
        .parent()
        .ok_or("Destination ZIP invalide")?
        .canonicalize()
        .map_err(|_| "Destination ZIP inaccessible")?;
    if parent.starts_with(&source) || destination.symlink_metadata().is_ok() {
        return Err("Choisissez une destination ZIP libre, hors de l’application.".into());
    }
    let staging = tempfile::tempdir_in(&parent).map_err(|_| "Préparation du ZIP impossible")?;
    let zip = staging.path().join("application.zip");
    let status = Command::new("/usr/bin/ditto")
        .args(["-c", "-k", "--sequesterRsrc", "--keepParent"])
        .arg(&source)
        .arg(&zip)
        .env_remove("DITTONORSRC")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|_| "Impossible de lancer la compression du ZIP")?;
    if !status.success() {
        return Err("Échec de la création du ZIP.".into());
    }
    // Same filesystem, atomic no-clobber publication of the finished archive.
    fs::hard_link(&zip, destination)
        .map_err(|_| "Impossible de publier le ZIP ou destination déjà occupée")?;
    Ok(())
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;
    #[test]
    fn application_zip_keeps_the_bundle_and_preserves_a_destination() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("Fixture.app");
        std::fs::create_dir_all(source.join("Contents")).unwrap();
        std::fs::write(source.join("Contents/Info.plist"), b"fixture").unwrap();
        let destination = root.path().join("Fixture.zip");
        archive_application(&source, &destination).unwrap();
        let listing = std::process::Command::new("/usr/bin/unzip")
            .arg("-Z1")
            .arg(&destination)
            .output()
            .unwrap();
        assert!(listing.status.success());
        assert!(
            String::from_utf8_lossy(&listing.stdout).contains("Fixture.app/Contents/Info.plist")
        );
        assert!(archive_application(&source, &destination).is_err());
        assert!(archive_application(&source, &source.join("Recursive.zip")).is_err());
    }
}

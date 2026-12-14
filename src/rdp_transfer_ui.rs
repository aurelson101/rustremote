//! Shared GTK controls for transfers that RustRemote can measure.
use crate::rdp_transfer::{self, Progress, Transfer};
use gtk::prelude::*;
use std::{cell::RefCell, path::PathBuf, rc::Rc, sync::Arc, time::Duration};

#[derive(Default)]
struct State {
    running: Option<Arc<Progress>>,
    last: Option<Transfer>,
}

#[derive(Clone)]
struct Controls {
    state: Rc<RefCell<State>>,
    share: PathBuf,
    text: fn(&str) -> String,
    status: gtk::glib::WeakRef<gtk::Label>,
    progress: gtk::glib::WeakRef<gtk::ProgressBar>,
    retry: gtk::glib::WeakRef<gtk::Button>,
    cancel: gtk::glib::WeakRef<gtk::Button>,
}

impl Controls {
    fn start(&self, transfer: Transfer) {
        let text = self.text;
        let Some(status) = self.status.upgrade() else {
            return;
        };
        let Some(bar) = self.progress.upgrade() else {
            return;
        };
        let progress = Arc::new(Progress::default());
        {
            let mut state = self.state.borrow_mut();
            if state.running.is_some() {
                return;
            }
            state.last = Some(transfer.clone());
            state.running = Some(progress.clone());
        }
        if let Some(retry) = self.retry.upgrade() {
            retry.set_sensitive(false);
        }
        if let Some(cancel) = self.cancel.upgrade() {
            cancel.set_sensitive(true);
        }
        status.set_text(&text("Préparation de la copie…"));
        bar.set_fraction(0.0);
        bar.set_text(None);
        let (send, receive) = std::sync::mpsc::sync_channel(1);
        let worker_progress = progress.clone();
        let share = self.share.clone();
        std::thread::spawn(move || {
            let _ = send.send(rdp_transfer::copy(&share, &transfer, &worker_progress));
        });
        let controls = self.clone();
        gtk::glib::timeout_add_local(Duration::from_millis(150), move || {
            let (Some(status), Some(bar)) =
                (controls.status.upgrade(), controls.progress.upgrade())
            else {
                progress.cancel();
                return gtk::glib::ControlFlow::Break;
            };
            let result = match receive.try_recv() {
                Ok(result) => Some(result),
                Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                    Some(Err("Copie interrompue.".into()))
                }
                Err(std::sync::mpsc::TryRecvError::Empty) => None,
            };
            if let Some(result) = result {
                controls.state.borrow_mut().running = None;
                if let Some(cancel) = controls.cancel.upgrade() {
                    cancel.set_sensitive(false);
                }
                if let Some(retry) = controls.retry.upgrade() {
                    retry.set_sensitive(result.is_err());
                }
                match result {
                    Ok(()) => {
                        bar.set_fraction(1.0);
                        status.set_text(&text("Fichier copié."));
                    }
                    Err(message) => status.set_text(&text(&message)),
                }
                return gtk::glib::ControlFlow::Break;
            }
            if let Some((copied, total)) = progress.bytes() {
                bar.set_fraction(if total == 0 {
                    0.0
                } else {
                    copied as f64 / total as f64
                });
                let sizes = format!(
                    "{} / {}",
                    gtk::glib::format_size(copied),
                    gtk::glib::format_size(total)
                );
                bar.set_text(Some(&sizes));
                if copied == total {
                    status.set_text(&text("Finalisation de la copie…"));
                } else {
                    status.set_text(&text("Copie en cours…"));
                }
            }
            gtk::glib::ControlFlow::Continue
        });
    }
}

fn choose_file(
    parent: &gtk::Window,
    title: &str,
    action: gtk::FileChooserAction,
    base: Option<&std::path::Path>,
    name: Option<&str>,
    selected: impl Fn(PathBuf) + 'static,
) {
    let chooser = gtk::FileChooserNative::new(Some(title), Some(parent), action, None, None);
    if let Some(base) = base {
        let _ = chooser.set_current_folder(Some(&gtk::gio::File::for_path(base)));
    }
    if let Some(name) = name {
        chooser.set_current_name(name);
    }
    chooser.connect_response(move |chooser, response| {
        if response == gtk::ResponseType::Accept
            && let Some(path) = chooser.file().and_then(|file| file.path())
        {
            selected(path);
        }
        chooser.destroy();
    });
    chooser.show();
}

pub fn panel(share: PathBuf, text: fn(&str) -> String) -> gtk::Box {
    let area = gtk::Box::new(gtk::Orientation::Vertical, 6);
    let status = gtk::Label::new(Some(&text(
        "Copie mesurée entre ce poste et le dossier RDP partagé.",
    )));
    status.set_wrap(true);
    status.set_xalign(0.0);
    area.append(&status);
    let progress = gtk::ProgressBar::new();
    progress.set_show_text(true);
    area.append(&progress);
    let actions = gtk::Box::new(gtk::Orientation::Vertical, 5);
    let send = gtk::Button::with_label(&text("Copier un fichier vers le partage…"));
    let receive = gtk::Button::with_label(&text("Récupérer un fichier du partage…"));
    let cancel = gtk::Button::with_label(&text("Annuler la copie"));
    let retry = gtk::Button::with_label(&text("Réessayer la copie"));
    for button in [&send, &receive, &cancel, &retry] {
        actions.append(button);
    }
    area.append(&actions);
    cancel.set_sensitive(false);
    retry.set_sensitive(false);
    let controls = Controls {
        state: Rc::new(RefCell::new(State::default())),
        share,
        text,
        status: status.downgrade(),
        progress: progress.downgrade(),
        retry: retry.downgrade(),
        cancel: cancel.downgrade(),
    };
    let view = controls.clone();
    send.connect_clicked(move |button| {
        if view.state.borrow().running.is_some() {
            return;
        }
        let Some(parent) = button
            .root()
            .and_then(|root| root.downcast::<gtk::Window>().ok())
        else {
            return;
        };
        let view = view.clone();
        choose_file(
            &parent,
            &text("Copier un fichier vers le partage…"),
            gtk::FileChooserAction::Open,
            None,
            None,
            move |source| view.start(Transfer::Send { source }),
        );
    });
    let view = controls.clone();
    receive.connect_clicked(move |button| {
        if view.state.borrow().running.is_some() {
            return;
        }
        let Some(parent) = button
            .root()
            .and_then(|root| root.downcast::<gtk::Window>().ok())
        else {
            return;
        };
        let weak = parent.downgrade();
        let view = view.clone();
        let initial_folder = view.share.clone();
        choose_file(
            &parent,
            &text("Récupérer un fichier du partage…"),
            gtk::FileChooserAction::Open,
            Some(&initial_folder),
            None,
            move |source| {
                let Some(parent) = weak.upgrade() else { return };
                let name = source
                    .file_name()
                    .and_then(|name| name.to_str())
                    .map(str::to_owned);
                let view = view.clone();
                choose_file(
                    &parent,
                    &text("Enregistrer la copie locale"),
                    gtk::FileChooserAction::Save,
                    None,
                    name.as_deref(),
                    move |destination| {
                        view.start(Transfer::Receive {
                            source: source.clone(),
                            destination,
                        })
                    },
                );
            },
        );
    });
    let view = controls.clone();
    cancel.connect_clicked(move |_| {
        if let Some(progress) = view.state.borrow().running.as_ref() {
            progress.cancel();
        }
    });
    retry.connect_clicked(move |_| {
        let task = controls.state.borrow().last.clone();
        if let Some(task) = task {
            controls.start(task);
        }
    });
    area
}

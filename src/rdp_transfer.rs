//! Measured, local copies through the selected RDP share. FreeRDP owns remote I/O.
use std::{
    fs,
    io::{Read, Write},
    path::{Component, Path, PathBuf},
    sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed},
};

#[derive(Clone)]
pub enum Transfer {
    Send {
        source: PathBuf,
    },
    Receive {
        source: PathBuf,
        destination: PathBuf,
    },
}

#[derive(Default)]
pub struct Progress {
    total: AtomicU64,
    copied: AtomicU64,
    ready: AtomicBool,
    cancelled: AtomicBool,
}
impl Progress {
    pub fn bytes(&self) -> Option<(u64, u64)> {
        self.ready
            .load(std::sync::atomic::Ordering::Acquire)
            .then(|| (self.copied.load(Relaxed), self.total.load(Relaxed)))
    }
    pub fn cancel(&self) {
        self.cancelled.store(true, Relaxed);
    }
    fn check(&self) -> Result<(), &'static str> {
        if self.cancelled.load(Relaxed) {
            Err("Copie annulée.")
        } else {
            Ok(())
        }
    }
}

fn directory(path: &Path) -> Result<PathBuf, &'static str> {
    if !path.is_absolute() || path.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("Choisissez un dossier local absolu.");
    }
    for parent in path.ancestors().filter(|p| !p.as_os_str().is_empty()) {
        if !crate::sftp_platform::metadata(parent).is_ok_and(|m| m.is_dir()) {
            return Err("Dossier inaccessible ou lien symbolique refusé.");
        }
    }
    path.canonicalize()
        .map_err(|_| "Dossier inaccessible ou lien symbolique refusé.")
}

fn existing_destination(path: &Path) -> Result<bool, &'static str> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(_) => Err("Impossible de vérifier la destination."),
    }
}

fn share_name(source: &Path) -> Result<&str, &'static str> {
    let name = source
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or("Nom de fichier incompatible avec le partage RDP.")?;
    let stem = name.split('.').next().unwrap_or("").to_ascii_uppercase();
    let reserved = matches!(stem.as_str(), "CON" | "AUX" | "PRN" | "NUL")
        || ["COM", "LPT"].iter().any(|p| {
            stem.strip_prefix(p).is_some_and(|s| {
                matches!(
                    s,
                    "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                )
            })
        });
    if reserved
        || name.ends_with(['.', ' '])
        || name.contains(['<', '>', ':', '"', '/', '\\', '|', '?', '*'])
        || name.chars().any(char::is_control)
    {
        return Err("Nom de fichier incompatible avec le partage RDP.");
    }
    Ok(name)
}

pub fn copy(share: &Path, transfer: &Transfer, progress: &Progress) -> Result<(), String> {
    progress.check()?;
    let checked_share = directory(share)?;
    let (source, destination, staging_parent) = match transfer {
        Transfer::Send { source } => {
            let parent = share.parent().ok_or("Dossier partagé invalide.")?;
            (source, share.join(share_name(source)?), parent)
        }
        Transfer::Receive {
            source,
            destination,
        } => {
            let parent = destination.parent().ok_or("Destination invalide.")?;
            let source_parent = directory(source.parent().ok_or("Source invalide.")?)?;
            let destination_parent = directory(parent)?;
            if !source_parent.starts_with(&checked_share)
                || destination_parent.starts_with(&checked_share)
            {
                return Err(
                    "Sélectionnez un fichier dans le partage et une destination hors du partage."
                        .into(),
                );
            }
            (source, destination.clone(), parent)
        }
    };
    let source_parent = source.parent().ok_or("Source invalide.")?;
    let checked_source = directory(source_parent)?;
    let destination_parent = destination.parent().ok_or("Destination invalide.")?;
    let checked_parent = directory(destination_parent)?;
    if existing_destination(&destination)? {
        return Err("Un fichier existe déjà à la destination. Aucun écrasement.".into());
    }
    let mut input = crate::sftp_platform::read(source, false)
        .map_err(|_| "Sélectionnez un fichier ordinaire accessible, sans lien.")?;
    let before = input
        .metadata()
        .map_err(|_| "Impossible d’inspecter le fichier source.")?;
    let total = before.len();
    let modified = before
        .modified()
        .map_err(|_| "Impossible d’inspecter le fichier source.")?;
    if directory(source_parent)? != checked_source {
        return Err("Le dossier source a changé pendant la copie.".into());
    }
    let staging = tempfile::tempdir_in(staging_parent)
        .map_err(|_| "Impossible de préparer un fichier temporaire privé.")?;
    let payload = staging.path().join("payload");
    let mut output = crate::sftp_platform::create(&payload)
        .map_err(|_| "Impossible de créer le fichier temporaire.")?;
    progress.total.store(total, Relaxed);
    progress
        .ready
        .store(true, std::sync::atomic::Ordering::Release);
    let mut buffer = vec![0_u8; 256 * 1024];
    let mut copied = 0;
    while copied < total {
        progress.check()?;
        let limit = (total - copied).min(buffer.len() as u64) as usize;
        let n = input
            .read(&mut buffer[..limit])
            .map_err(|_| "Erreur de lecture du fichier source.")?;
        if n == 0 {
            return Err("Le fichier source a changé pendant la copie.".into());
        }
        output
            .write_all(&buffer[..n])
            .map_err(|_| "Échec d’écriture. Vérifiez l’espace disque et les permissions.")?;
        copied += n as u64;
        progress.copied.store(copied, Relaxed);
    }
    let after = input
        .metadata()
        .map_err(|_| "Impossible d’inspecter le fichier source.")?;
    if after.len() != total || after.modified().ok() != Some(modified) {
        return Err("Le fichier source a changé pendant la copie.".into());
    }
    output
        .sync_all()
        .map_err(|_| "Impossible de finaliser le fichier copié.")?;
    drop(output);
    progress.check()?;
    if directory(share)? != checked_share || directory(destination_parent)? != checked_parent {
        return Err("Le dossier de destination a changé pendant la copie.".into());
    }
    crate::sftp_platform::publish(&payload, &destination)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copies_both_ways_without_overwriting_or_publishing_on_failure() {
        let temp = tempfile::tempdir().unwrap();
        let root = temp.path().canonicalize().unwrap();
        // Windows file operations use normal drive-letter paths.
        #[cfg(windows)]
        let root = PathBuf::from(root.to_str().unwrap().trim_start_matches(r"\\?\"));
        let share = root.join("share");
        let target = root.join("local");
        fs::create_dir(&share).unwrap();
        fs::create_dir(&target).unwrap();
        let source = root.join("fichier-é.bin");
        let content = vec![42; 700_001];
        fs::write(&source, &content).unwrap();
        let send = Transfer::Send {
            source: source.clone(),
        };
        let progress = Progress::default();
        copy(&share, &send, &progress).unwrap();
        assert_eq!(progress.bytes(), Some((700_001, 700_001)));
        let destination = target.join("copie.bin");
        copy(
            &share,
            &Transfer::Receive {
                source: share.join(source.file_name().unwrap()),
                destination: destination.clone(),
            },
            &Progress::default(),
        )
        .unwrap();
        assert_eq!(fs::read(destination).unwrap(), content);
        assert!(copy(&share, &send, &Progress::default()).is_err());
        assert_eq!(
            fs::read(share.join(source.file_name().unwrap())).unwrap(),
            content
        );
        let cancel = Progress::default();
        cancel.cancel();
        let new = root.join("after-cancel");
        fs::write(&new, [1]).unwrap();
        assert!(copy(&share, &Transfer::Send { source: new }, &cancel).is_err());
        assert!(!share.join("after-cancel").exists());
        let escaped = target.join("escape");
        assert!(
            copy(
                &share,
                &Transfer::Receive {
                    source,
                    destination: escaped.clone()
                },
                &Progress::default()
            )
            .is_err()
        );
        assert!(!escaped.exists());
    }
}

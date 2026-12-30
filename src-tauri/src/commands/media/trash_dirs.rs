use crate::errors::CommandError;
use std::path::{Path, PathBuf};

/// The Trash folders a file at `target` may have gone to: the user's
/// `~/.Trash`, plus the `.Trashes/<uid>` folder of the volume when the file
/// lives on another drive (macOS keeps trashed files on their own volume).
#[cfg(unix)]
pub(super) fn trash_dirs_for(target: &Path) -> Vec<PathBuf> {
    use std::os::unix::fs::MetadataExt;
    let mut dirs = Vec::new();
    let home = dirs::home_dir();
    if let Some(home) = &home {
        dirs.push(home.join(".Trash"));
    }
    let mut parts = target.components();
    let on_volume = matches!(parts.next(), Some(std::path::Component::RootDir))
        && parts
            .next()
            .map(|c| c.as_os_str() == "Volumes")
            .unwrap_or(false);
    if on_volume {
        if let (Some(volume), Some(uid)) = (
            parts.next(),
            home.as_ref()
                .and_then(|home| std::fs::metadata(home).ok())
                .map(|metadata| metadata.uid()),
        ) {
            dirs.push(
                PathBuf::from("/Volumes")
                    .join(volume.as_os_str())
                    .join(".Trashes")
                    .join(uid.to_string()),
            );
        }
    }
    dirs
}

/// Windows has no Trash folder to search: see `RecycleBin`.
#[cfg(not(unix))]
pub(super) fn trash_dirs_for(_target: &Path) -> Vec<PathBuf> {
    Vec::new()
}

pub(super) fn move_back(entry: &Path, target: &Path) -> Result<(), CommandError> {
    if std::fs::rename(entry, target).is_ok() {
        return Ok(());
    }
    // Cross-filesystem fallback (e.g. trash on another volume).
    std::fs::copy(entry, target)
        .map_err(|e| CommandError::io(format!("Could not restore {}: {}", target.display(), e)))?;
    std::fs::remove_file(entry)
        .map_err(|e| CommandError::io(format!("Could not restore {}: {}", target.display(), e)))?;
    Ok(())
}

/// The Windows Recycle Bin, listed once per Undo. Empty on other systems.
#[derive(Default)]
pub(super) struct RecycleBin {
    #[cfg(windows)]
    items: Option<Vec<trash::TrashItem>>,
}

impl RecycleBin {
    /// Put back the file most recently deleted from `target`, with the given
    /// size when the caller knows one. `Ok(false)` when there is none.
    #[cfg(windows)]
    pub(super) fn restore(
        &mut self,
        target: &Path,
        size: Option<i64>,
    ) -> Result<bool, CommandError> {
        use trash::os_limited::{list, metadata, restore_all};
        let items = match &mut self.items {
            Some(items) => items,
            none => none.insert(list()?),
        };
        // The bin keeps the full path as it is on disk; ours may differ in case
        // or use a short name such as `RUNNER~1`.
        let same_form = |path: &Path| path.to_string_lossy().to_lowercase();
        let wanted = match (target.parent().map(dunce::canonicalize), target.file_name()) {
            (Some(Ok(parent)), Some(name)) => same_form(&parent.join(name)),
            _ => same_form(target),
        };
        let found = items
            .iter()
            .filter(|item| same_form(&item.original_path()) == wanted)
            .filter(|item| {
                size.is_none_or(|size| {
                    metadata(item).is_ok_and(|m| m.size.size() == Some(size.max(0) as u64))
                })
            })
            .max_by_key(|item| item.time_deleted);
        let Some(item) = found else {
            return Ok(false);
        };
        restore_all([item.clone()])?;
        Ok(true)
    }

    #[cfg(not(windows))]
    pub(super) fn restore(
        &mut self,
        _target: &Path,
        _size: Option<i64>,
    ) -> Result<bool, CommandError> {
        Ok(false)
    }
}

pub(super) struct TrashEntry {
    pub(super) path: PathBuf,
    pub(super) size: u64,
}

pub(super) fn list_trash_entries(trash: &std::path::Path) -> Vec<TrashEntry> {
    let mut entries = Vec::new();
    let Ok(dir) = std::fs::read_dir(trash) else {
        return entries;
    };
    for entry in dir.flatten() {
        let path = entry.path();
        let Ok(metadata) = entry.metadata() else {
            continue;
        };
        if !metadata.is_file() {
            continue;
        }
        entries.push(TrashEntry {
            path,
            size: metadata.len(),
        });
    }
    entries
}

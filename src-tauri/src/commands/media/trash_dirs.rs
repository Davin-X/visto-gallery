use std::path::PathBuf;

/// The Trash folders a file at `target` may have gone to: the user's
/// `~/.Trash`, plus the `.Trashes/<uid>` folder of the volume when the file
/// lives on another drive (macOS keeps trashed files on their own volume).
#[cfg(unix)]
pub(super) fn trash_dirs_for(target: &std::path::Path) -> Vec<PathBuf> {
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

// shortcut: Undo cannot find files in the Windows Recycle Bin and reports them as
// not found; use `trash::os_limited` before shipping a Windows build.
#[cfg(not(unix))]
pub(super) fn trash_dirs_for(_target: &std::path::Path) -> Vec<PathBuf> {
    Vec::new()
}

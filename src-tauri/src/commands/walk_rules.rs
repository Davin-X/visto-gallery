//! Which folders a walk of the user's files may enter: shared by library scans,
//! camera-card import and the duplicate finder.

/// Folders that never hold the user's own media, even inside a folder the
/// user picked: installs, Windows recycle bin and system data, Synology thumbnails.
const SKIP_DIR_NAMES: &[&str] = &[
    "node_modules",
    "$RECYCLE.BIN",
    "System Volume Information",
    "@eaDir",
];
/// Directory extensions macOS treats as a single package.
const PACKAGE_EXTENSIONS: &[&str] = &[
    "app",
    "bundle",
    "framework",
    "photoslibrary",
    "playground",
    "rtfd",
    "xcworkspace",
    "xcodeproj",
];

/// Whether the walk may enter this entry. The root itself is always allowed,
/// even when it is a hidden folder the user deliberately picked.
pub(crate) fn is_walkable(entry: &walkdir::DirEntry) -> bool {
    if entry.depth() == 0 {
        return true;
    }
    let name = entry.file_name().to_string_lossy();
    if name.starts_with('.') {
        return false;
    }
    if entry.file_type().is_dir() {
        if SKIP_DIR_NAMES
            .iter()
            .any(|skip| name.eq_ignore_ascii_case(skip))
        {
            return false;
        }
        // ~/Library holds app caches and installs; a "Library" folder elsewhere may be the user's.
        if name.eq_ignore_ascii_case("Library")
            && entry.path().parent() == dirs::home_dir().as_deref()
        {
            return false;
        }
        if let Some(extension) = entry.path().extension().and_then(|ext| ext.to_str()) {
            if PACKAGE_EXTENSIONS
                .iter()
                .any(|package| extension.eq_ignore_ascii_case(package))
            {
                return false;
            }
        }
    }
    true
}

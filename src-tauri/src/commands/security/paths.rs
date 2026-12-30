//! Path trust and import authorization.
//!
//! `scan_library` and `import_files` register what they read as library roots,
//! and a registered root widens the asset-protocol scope and every root-based
//! path check. So the paths they accept must come from the user, not from
//! whatever the webview sends. A path is accepted when it is:
//!
//! - granted: returned by a native picker opened in Rust
//!   ([`pick_source_folders`], [`pick_media_files`]) or dropped onto the
//!   window (recorded by the drag-drop handler in `lib.rs`);
//! - already a registered root, or inside one (rescans, re-imports); or
//! - an inferred sidebar folder that holds cataloged items (legacy rescans).

use std::collections::HashSet;
use std::path::{Path, PathBuf, MAIN_SEPARATOR};

use sqlx::SqlitePool;
use tauri::Manager;
use tauri::State;
use tauri_plugin_dialog::DialogExt;

use crate::errors::CommandError;
use crate::AppState;

/// Normalize a folder path so comparisons do not depend on a trailing slash.
/// A filesystem root keeps its separator: on Windows a bare `D:` would mean
/// the current folder on that drive.
pub(crate) fn normalize_root(path: &str) -> String {
    #[cfg(windows)]
    let path = &path.replace('/', "\\");
    let trimmed = path.trim_end_matches(MAIN_SEPARATOR);
    if trimmed.is_empty() || (cfg!(windows) && trimmed.ends_with(':')) {
        path[..path.len().min(trimmed.len() + 1)].to_string()
    } else {
        trimmed.to_string()
    }
}

/// `root` ending in exactly one separator: the prefix of every path inside it.
pub(crate) fn folder_prefix(root: &str) -> String {
    let mut prefix = normalize_root(root);
    if !prefix.ends_with(MAIN_SEPARATOR) {
        prefix.push(MAIN_SEPARATOR);
    }
    prefix
}

/// Resolve a path to its canonical form when possible. Falls back to
/// canonicalizing the parent and re-attaching the file name for paths that do
/// not exist yet (e.g. a write destination), so validation still works for
/// not-yet-created files.
pub(crate) fn canonical_path(path: &str) -> Option<PathBuf> {
    let p = Path::new(path);
    if let Ok(c) = p.canonicalize() {
        return Some(c);
    }
    if let Some(parent) = p.parent() {
        if let Ok(pc) = parent.canonicalize() {
            if let Some(name) = p.file_name() {
                return Some(pc.join(name));
            }
        }
    }
    None
}

/// Roots that may be granted to the asset protocol.
///
/// A catalog restored from a backup can list any folder, so a granted root has
/// to pass a sanity check before it widens the `asset://` scope: it must be an
/// existing folder under the user's home or a mounted volume, and never `/`
/// (see [`is_shared_location`] for what that means on Windows).
/// Rows that fail stay in `library_folders` so the user can re-locate or remove
/// them; they simply do not get file access.
pub(crate) fn grantable_root(folder: &str, home: &Path) -> Result<PathBuf, String> {
    let path = Path::new(folder);
    if !path.is_absolute() {
        return Err("not an absolute path".to_string());
    }
    let canonical = path
        .canonicalize()
        .map_err(|error| format!("does not exist or cannot be read: {error}"))?;
    if cfg!(unix) && canonical == Path::new("/") {
        return Err("refuses the filesystem root".to_string());
    }
    if !canonical.is_dir() {
        return Err("not a folder".to_string());
    }
    let home = home.canonicalize().unwrap_or_else(|_| home.to_path_buf());
    let under_home = canonical.starts_with(&home);
    if !under_home && !is_shared_location(&canonical, &home) {
        return Err("outside the user's home folder and mounted volumes".to_string());
    }
    Ok(dunce::simplified(&canonical).to_path_buf())
}

/// Folders outside home that may hold photos: anything on a mounted volume.
#[cfg(not(windows))]
fn is_shared_location(canonical: &Path, _home: &Path) -> bool {
    canonical.starts_with("/Volumes") && canonical != Path::new("/Volumes")
}

/// Folders outside home that may hold photos: other drives, network shares and
/// ordinary folders on the system drive. Windows' own folders, and any folder
/// that contains them or the user's home (such as `C:\`), are refused.
#[cfg(windows)]
fn is_shared_location(canonical: &Path, home: &Path) -> bool {
    let system: Vec<PathBuf> = [
        "SystemRoot",
        "ProgramFiles",
        "ProgramFiles(x86)",
        "ProgramData",
    ]
    .iter()
    .filter_map(std::env::var_os)
    .filter_map(|dir| Path::new(&dir).canonicalize().ok())
    .collect();
    // Without the system folders there is nothing to check against.
    !system.is_empty()
        && !home.starts_with(canonical)
        && !system
            .iter()
            .any(|dir| canonical.starts_with(dir) || dir.starts_with(canonical))
}

/// True when `path` sits inside `root`. Uses a real directory-boundary check so
/// `/Photos2/a.jpg` is never counted as part of `/Photos`.
pub(crate) fn path_is_inside(path: &str, root: &str) -> bool {
    normalize_root(path).starts_with(&folder_prefix(root))
}

pub(crate) fn is_path_under_registered_roots(path: &str, registered: &[String]) -> bool {
    let Some(candidate) = canonical_path(path) else {
        return false;
    };
    registered.iter().any(|root| {
        let root_canonical =
            canonical_path(root).unwrap_or_else(|| PathBuf::from(normalize_root(root)));
        candidate == root_canonical || candidate.starts_with(&root_canonical)
    })
}

/// Validate that `path` resolves (after canonicalization, so symlinks and
/// `..` segments cannot escape) to a location inside one of the registered
/// library folders.
///
/// Returns an error when no roots are registered: an empty root set means
/// "deny everything", not "allow everything".
pub fn validate_path_under_registered_roots(
    path: &str,
    registered: &[String],
) -> Result<(), CommandError> {
    if registered.is_empty() {
        return Err(CommandError::path(
            "No registered library folders; path access denied.".to_string(),
        ));
    }
    if is_path_under_registered_roots(path, registered) {
        Ok(())
    } else {
        Err(CommandError::path(
            "Path is outside registered library folders.".to_string(),
        ))
    }
}

/// Canonical paths the user handed to the app during this session.
#[derive(Default)]
pub struct GrantedPaths(std::sync::Mutex<HashSet<PathBuf>>);

impl GrantedPaths {
    pub fn grant<I, P>(&self, paths: I)
    where
        I: IntoIterator<Item = P>,
        P: AsRef<Path>,
    {
        let Ok(mut set) = self.0.lock() else {
            return;
        };
        for path in paths {
            if let Ok(canonical) = path.as_ref().canonicalize() {
                set.insert(canonical);
            }
        }
    }

    /// True only when `path` itself was handed over, not merely a folder above it.
    pub fn is_exact(&self, path: &Path) -> bool {
        let Ok(canonical) = path.canonicalize() else {
            return false;
        };
        self.0.lock().is_ok_and(|set| set.contains(&canonical))
    }

    /// True when `path` is a granted path or sits inside a granted folder.
    pub fn covers(&self, path: &Path) -> bool {
        let Ok(canonical) = path.canonicalize() else {
            return false;
        };
        let Ok(set) = self.0.lock() else {
            return false;
        };
        set.iter().any(|granted| canonical.starts_with(granted))
    }
}

/// Reject a scan or import path the user never chose.
pub(crate) async fn authorize_import_path(
    path: &str,
    db: &SqlitePool,
    grants: &GrantedPaths,
) -> Result<(), CommandError> {
    if grants.covers(Path::new(path)) {
        return Ok(());
    }
    let registered: Vec<String> = sqlx::query_scalar("SELECT path FROM library_folders")
        .fetch_all(db)
        .await?;
    if !registered.is_empty() && validate_path_under_registered_roots(path, &registered).is_ok() {
        return Ok(());
    }
    if is_inferred_catalog_folder(path, db).await? {
        return Ok(());
    }
    Err(CommandError::path(format!(
        "'{}' was not chosen in a file picker or dropped onto the window.",
        path
    )))
}

/// True when `path` is exactly the sidebar bucket that already-cataloged
/// items are grouped under.
async fn is_inferred_catalog_folder(path: &str, db: &SqlitePool) -> Result<bool, CommandError> {
    let root = normalize_root(path);
    if root.is_empty() || root.ends_with(MAIN_SEPARATOR) {
        return Ok(false);
    }
    let prefix = folder_prefix(&root);
    let sample: Option<String> = sqlx::query_scalar(
        "SELECT path FROM media_items WHERE substr(path, 1, length(?)) = ? LIMIT 1",
    )
    .bind(&prefix)
    .bind(&prefix)
    .fetch_optional(db)
    .await?;
    Ok(sample
        .is_some_and(|item| crate::commands::library::inferred_folder_root(&item) == Some(root)))
}

fn paths_to_strings(paths: Vec<tauri_plugin_dialog::FilePath>) -> Vec<String> {
    paths
        .into_iter()
        .filter_map(|p| p.into_path().ok())
        .map(|p| p.to_string_lossy().into_owned())
        .collect()
}

/// Native folder picker for adding library sources. Picked folders are
/// granted for this session. Returns an empty list when cancelled.
#[tauri::command]
pub async fn pick_source_folders(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<String>, CommandError> {
    let picked = app
        .dialog()
        .file()
        .set_title("Choose source folders")
        .blocking_pick_folders()
        .map(paths_to_strings)
        .unwrap_or_default();
    state.grants.grant(&picked);
    Ok(picked)
}

/// Native file picker for importing individual media files. Picked files are
/// granted for this session. Returns an empty list when cancelled.
#[tauri::command]
pub async fn pick_media_files(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Vec<String>, CommandError> {
    let extensions = crate::commands::supported_extensions();
    let ext_refs: Vec<&str> = extensions.iter().map(String::as_str).collect();
    let picked = app
        .dialog()
        .file()
        .add_filter("Media", &ext_refs)
        .blocking_pick_files()
        .map(paths_to_strings)
        .unwrap_or_default();
    state.grants.grant(&picked);
    Ok(picked)
}

/// Native file picker for an ambient audio track played under a slideshow.
/// The picked file is granted for this session so the asset protocol can serve
/// it, and the path is returned so the frontend can save it as a setting.
#[tauri::command]
pub async fn pick_ambient_audio(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<Option<String>, CommandError> {
    // Only formats WKWebView can decode. ogg and ADTS aac do not play in the
    // webview, so offering them would pick a track that silently fails.
    let picked = app
        .dialog()
        .file()
        .set_title("Choose an ambient audio track")
        .add_filter("Audio", &["mp3", "m4a", "wav", "flac"])
        .blocking_pick_files()
        .map(paths_to_strings)
        .unwrap_or_default();
    let Some(path) = picked.first() else {
        return Ok(None);
    };
    state.grants.grant(&picked);
    // The show loads the track through the asset protocol, so the picked file
    // must be in its scope. `grants` is the import authorization allowlist, not
    // the asset scope — without this the track 404s.
    if let Ok(canonical) = std::path::Path::new(path).canonicalize() {
        let _ = app.asset_protocol_scope().allow_file(&canonical);
    }
    Ok(Some(path.clone()))
}

/// Validate and expand a folder path entered directly by the user (e.g. pasted).
/// Expands `~/` using the user's home directory.
pub(crate) fn resolve_source_path(path: &str, home: &Path) -> Result<PathBuf, CommandError> {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return Err(CommandError::path("Please enter a folder path."));
    }
    let expanded = if let Some(suffix) = trimmed.strip_prefix("~/") {
        home.join(suffix)
    } else if trimmed == "~" {
        home.to_path_buf()
    } else {
        PathBuf::from(trimmed)
    };
    grantable_root(&expanded.to_string_lossy(), home)
        .map_err(|error| CommandError::path(format!("Cannot use that folder: {error}.")))
}

/// Validate and grant a folder path entered directly by the user (e.g. pasted).
/// The path is authorized for scanning and granted to the asset scope.
#[tauri::command]
pub async fn add_source_path(
    path: String,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<String, CommandError> {
    let home = app
        .path()
        .home_dir()
        .unwrap_or_else(|_| PathBuf::from("/Users"));
    let canonical = resolve_source_path(&path, &home)?;
    let canonical_str = canonical.to_string_lossy().into_owned();
    state.grants.grant([&canonical]);
    let _ = app.asset_protocol_scope().allow_directory(&canonical, true);
    Ok(canonical_str)
}

#[cfg(test)]
mod tests {
    #[cfg(windows)]
    use super::normalize_root;
    use super::{folder_prefix, grantable_root, path_is_inside, resolve_source_path, GrantedPaths};
    use std::fs;

    fn temp_tree() -> std::path::PathBuf {
        let root = std::env::temp_dir().join(format!("visto-grants-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(root.join("granted/sub")).unwrap();
        fs::create_dir_all(root.join("other")).unwrap();
        root
    }

    #[test]
    fn granted_folder_covers_itself_and_children_only() {
        let root = temp_tree();
        let grants = GrantedPaths::default();
        grants.grant([root.join("granted")]);

        assert!(grants.covers(&root.join("granted")));
        assert!(grants.covers(&root.join("granted/sub")));
        assert!(!grants.covers(&root.join("other")));
        assert!(!grants.covers(&root));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn dotdot_cannot_escape_a_grant() {
        let root = temp_tree();
        let grants = GrantedPaths::default();
        grants.grant([root.join("granted")]);

        assert!(!grants.covers(&root.join("granted/../other")));
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn nothing_is_covered_by_default() {
        let root = temp_tree();
        assert!(!GrantedPaths::default().covers(&root));
        let _ = fs::remove_dir_all(&root);
    }

    #[cfg(not(windows))]
    #[test]
    fn folder_prefix_ends_in_one_separator() {
        assert_eq!(folder_prefix("/Photos"), "/Photos/");
        assert_eq!(folder_prefix("/Photos//"), "/Photos/");
        assert_eq!(folder_prefix("/"), "/");
        assert!(!path_is_inside("/Photos 2/a.jpg", "/Photos"));
    }

    #[cfg(windows)]
    #[test]
    fn folder_prefix_ends_in_one_separator() {
        assert_eq!(folder_prefix("D:\\Photos"), "D:\\Photos\\");
        assert_eq!(folder_prefix("D:/Photos/"), "D:\\Photos\\");
        assert_eq!(folder_prefix("D:\\"), "D:\\");
        assert_eq!(normalize_root("D:\\"), "D:\\");
        assert!(!path_is_inside("D:\\Photos 2\\a.jpg", "D:\\Photos"));
    }

    #[test]
    fn only_home_and_mounted_volumes_are_grantable() {
        let root = temp_tree();
        let home = root.join("home");
        let pictures = home.join("Pictures");
        fs::create_dir_all(&pictures).unwrap();

        assert_eq!(
            grantable_root(&pictures.to_string_lossy(), &home).unwrap(),
            dunce::canonicalize(&pictures).unwrap()
        );
        assert!(grantable_root("/", &home).is_err());
        assert!(grantable_root("/Users", &home).is_err());
        assert!(grantable_root("/Volumes", &home).is_err());
        // Windows has no /Volumes: ordinary folders are fine, its own are not.
        let outside = grantable_root(&root.join("granted").to_string_lossy(), &home);
        assert_eq!(outside.is_ok(), cfg!(windows));
        #[cfg(windows)]
        for refused in [
            "C:\\",
            "C:\\Windows",
            "C:\\Windows\\System32",
            "C:\\Program Files",
        ] {
            assert!(grantable_root(refused, &home).is_err(), "{refused}");
        }
        assert!(grantable_root(&home.join("missing").to_string_lossy(), &home).is_err());
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn resolve_source_path_expands_tilde_and_validates_folders() {
        let root = temp_tree();
        let home = root.join("home");
        let photos = home.join("Photos");
        fs::create_dir_all(&photos).unwrap();

        // Expanding ~/Photos
        let resolved = resolve_source_path("~/Photos", &home).expect("resolve ~/Photos");
        assert_eq!(resolved, dunce::canonicalize(&photos).unwrap());

        // Expanding ~ directly
        let resolved_home = resolve_source_path("~", &home).expect("resolve ~");
        assert_eq!(resolved_home, dunce::canonicalize(&home).unwrap());

        // Empty path
        assert!(resolve_source_path("", &home).is_err());
        assert!(resolve_source_path("   ", &home).is_err());

        // Non-existent path
        assert!(resolve_source_path("~/NonExistent", &home).is_err());

        // File instead of folder
        let file = home.join("sample.jpg");
        fs::write(&file, b"test").unwrap();
        assert!(resolve_source_path(&file.to_string_lossy(), &home).is_err());

        let _ = fs::remove_dir_all(&root);
    }
}

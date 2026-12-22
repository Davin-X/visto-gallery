use super::*;
use crate::AppState;
use std::collections::HashMap;

/// Files opened this session that are not in the catalog (id -> item). The
/// preview commands fall back to it, since they only receive an item id.
#[derive(Default)]
pub struct LooseFiles(std::sync::Mutex<HashMap<String, MediaItem>>);

impl LooseFiles {
    pub fn get(&self, id: &str) -> Option<MediaItem> {
        self.0.lock().ok()?.get(id).cloned()
    }
}

/// Read files the user opened from Finder without adding them to the catalog,
/// so the viewer can play them the way Preview would.
#[tauri::command]
pub async fn inspect_open_files(
    paths: Vec<String>,
    state: State<'_, AppState>,
) -> Result<Vec<MediaItem>, CommandError> {
    inspect_granted_files(paths, &state.grants, &state.loose_files).await
}

pub(crate) async fn inspect_granted_files(
    paths: Vec<String>,
    grants: &GrantedPaths,
    loose: &LooseFiles,
) -> Result<Vec<MediaItem>, CommandError> {
    // Only paths Finder (or a picker) handed over this session may be read.
    if let Some(raw) = paths.iter().find(|raw| !grants.covers(Path::new(raw))) {
        return Err(CommandError::path(format!(
            "'{raw}' was not opened with the app."
        )));
    }
    let now = super::now_ms();
    let items = tokio::task::spawn_blocking(move || {
        let mut items: Vec<MediaItem> = paths
            .iter()
            .filter_map(|raw| inspect_media_file(Path::new(raw), now).map(|(item, _, _)| item))
            .collect();
        // Newest first, as `import_files` orders them: it is the one shown.
        items.sort_by_key(|a| std::cmp::Reverse(a.modified_at));
        items
    })
    .await
    .map_err(|e| CommandError::internal(format!("Inspect worker failed: {e}")))?;
    if let Ok(mut map) = loose.0.lock() {
        map.extend(items.iter().map(|item| (item.id.clone(), item.clone())));
    }
    Ok(items)
}

/// Most neighbours one "view all in folder" will read: a huge folder must not
/// stall the viewer.
const MAX_FOLDER_SIBLINGS: usize = 500;

/// Media files next to a file the user opened, read without cataloging them.
/// The opened file comes first so the viewer stays on it.
#[tauri::command]
pub async fn list_open_file_folder(
    path: String,
    app: tauri::AppHandle,
    state: State<'_, AppState>,
) -> Result<FolderListing, CommandError> {
    let listing = list_granted_folder(&path, &state.grants, &state.loose_files).await?;
    // Each sibling is served from its original path, like the opened file.
    let scope = app.asset_protocol_scope();
    for item in &listing.items {
        let _ = scope.allow_file(&item.path);
    }
    Ok(listing)
}

/// The opened file and its neighbours; `truncated` when the folder held more than the cap.
#[derive(serde::Serialize)]
pub struct FolderListing {
    pub items: Vec<MediaItem>,
    pub truncated: bool,
}

/// Sorts digit runs by value, so `img_2` comes before `img_10`.
fn natural_key(name: &str) -> String {
    let (mut key, mut digits) = (String::new(), String::new());
    for c in name.to_lowercase().chars().chain(['\0']) {
        if c.is_ascii_digit() {
            digits.push(c);
            continue;
        }
        if !digits.is_empty() {
            let number = digits.trim_start_matches('0');
            key.push_str(&format!("{:05}{number}", number.len()));
            digits.clear();
        }
        key.push(c);
    }
    key
}

pub(crate) async fn list_granted_folder(
    path: &str,
    grants: &GrantedPaths,
    loose: &LooseFiles,
) -> Result<FolderListing, CommandError> {
    let opened = PathBuf::from(path);
    // Only the exact file Finder handed over opens its folder, never a path the
    // page names on its own.
    // is_file: a granted folder is exact too, and must not open its parent.
    if !opened.is_file() || !grants.is_exact(&opened) {
        return Err(CommandError::path(format!(
            "'{path}' was not opened with the app."
        )));
    }
    let Some(folder) = opened.parent().map(Path::to_path_buf) else {
        return Err(CommandError::path(format!("'{path}' has no folder.")));
    };
    let now = super::now_ms();
    let (items, truncated) = tokio::task::spawn_blocking(move || {
        let mut paths: Vec<PathBuf> = std::fs::read_dir(&folder)
            .into_iter()
            .flatten()
            .flatten()
            // A symlink could point outside the granted folder.
            .filter(|entry| entry.file_type().is_ok_and(|kind| !kind.is_symlink()))
            .map(|entry| entry.path())
            .filter(|candidate| *candidate != opened)
            .collect();
        paths
            .sort_by_cached_key(|path| path.file_name().map(|n| natural_key(&n.to_string_lossy())));
        // Inspect in name order and stop at the cap, so a huge folder is not fully read.
        // One past the cap shows whether anything was left out.
        let mut siblings: Vec<MediaItem> = paths
            .iter()
            .filter_map(|candidate| inspect_media_file(candidate, now).map(|(item, _, _)| item))
            .take(MAX_FOLDER_SIBLINGS + 1)
            .collect();
        let truncated = siblings.len() > MAX_FOLDER_SIBLINGS;
        siblings.truncate(MAX_FOLDER_SIBLINGS);
        let mut items: Vec<MediaItem> = inspect_media_file(&opened, now)
            .map(|(item, _, _)| item)
            .into_iter()
            .collect();
        items.extend(siblings);
        (items, truncated)
    })
    .await
    .map_err(|e| CommandError::internal(format!("Folder worker failed: {e}")))?;
    if let Ok(mut map) = loose.0.lock() {
        map.extend(items.iter().map(|item| (item.id.clone(), item.clone())));
    }
    Ok(FolderListing { items, truncated })
}

/// Let the page add the folder of a file the user opened as a source: Finder
/// granted the file, not its folder, so `import_files` would refuse it.
#[tauri::command]
pub async fn grant_open_file_folder(
    path: String,
    state: State<'_, AppState>,
) -> Result<String, CommandError> {
    grant_folder_of_granted_file(&path, &state.grants)
}

pub(crate) fn grant_folder_of_granted_file(
    path: &str,
    grants: &GrantedPaths,
) -> Result<String, CommandError> {
    let file = Path::new(path);
    if !file.is_file() || !grants.is_exact(file) {
        return Err(CommandError::path(format!(
            "'{path}' was not opened with the app."
        )));
    }
    let folder = file
        .parent()
        .ok_or_else(|| CommandError::path(format!("'{path}' has no folder.")))?;
    grants.grant([folder]);
    Ok(folder.to_string_lossy().into_owned())
}

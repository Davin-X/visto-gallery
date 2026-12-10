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

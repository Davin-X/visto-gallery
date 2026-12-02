use std::path::Path;

use tauri::{AppHandle, Manager};

use crate::errors::CommandError;

pub(super) async fn ensure_cataloged(
    app: &AppHandle,
    db: &sqlx::SqlitePool,
    path: &str,
) -> Result<(), CommandError> {
    // A file opened from Finder this session plays without a catalog row.
    if app
        .state::<crate::AppState>()
        .grants
        .covers(Path::new(path))
    {
        return Ok(());
    }
    let exists: Option<String> = sqlx::query_scalar("SELECT path FROM media_items WHERE path = ?")
        .bind(path)
        .fetch_optional(db)
        .await?;
    if exists.is_none() {
        // Same check as `open_file`: the renderer cannot ask the backend to
        // copy an arbitrary file into a webview-readable folder.
        return Err(CommandError::path(
            "Path is not part of the catalog.".to_string(),
        ));
    }
    Ok(())
}

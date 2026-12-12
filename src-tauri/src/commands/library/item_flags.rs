//! Favorite, hidden, rating and color label, set on one item or a whole selection.

use super::*;

/// Ids as one JSON parameter for `json_each`: a selection can be the whole
/// library, and this keeps it to a single statement.
fn ids_json(ids: &[String]) -> String {
    json!(ids).to_string()
}

#[tauri::command]
pub async fn toggle_favorite(
    item_ids: Vec<String>,
    favorite: bool,
    catalog: State<'_, crate::Catalog>,
    app: tauri::AppHandle,
) -> Result<(), CommandError> {
    let db = super::get_db(&catalog)?;
    let changed = sqlx::query("UPDATE media_items SET favorite = ?, updated_at = ? WHERE id IN (SELECT value FROM json_each(?))")
        .bind(if favorite { 1i32 } else { 0i32 })
        .bind(super::now_ms())
        .bind(ids_json(&item_ids))
        .execute(&db)
        .await?
        .rows_affected();
    // The Favourites chip and the sidebar read catalog-wide counts from the
    // backend, so this flag change has to ask for them again. The frontend
    // debounces the refresh, which also collapses a bulk favouriting run.
    if changed > 0 {
        let _ = app.emit(super::LIBRARY_COUNTS_CHANGED, ());
    }
    Ok(())
}

#[tauri::command]
pub async fn toggle_hidden(
    item_ids: Vec<String>,
    hidden: bool,
    reason: Option<String>,
    catalog: State<'_, crate::Catalog>,
    app: tauri::AppHandle,
) -> Result<(), CommandError> {
    let db = super::get_db(&catalog)?;
    let changed = sqlx::query(
        "UPDATE media_items SET hidden = ?, hidden_reason = ?, updated_at = ? WHERE id IN (SELECT value FROM json_each(?))",
    )
    .bind(if hidden { 1i32 } else { 0i32 })
    .bind(if hidden {
        reason
            .filter(|value| !value.is_empty())
            .or(Some("manual".to_string()))
    } else {
        None
    })
    .bind(super::now_ms())
    .bind(ids_json(&item_ids))
    .execute(&db)
    .await?
    .rows_affected();
    // Newly hidden items must not stay readable in the cache folder.
    if hidden && changed > 0 {
        let paths: Vec<String> = sqlx::query_scalar(
            "SELECT path FROM media_items WHERE id IN (SELECT value FROM json_each(?))",
        )
        .bind(ids_json(&item_ids))
        .fetch_all(&db)
        .await?;
        if let Ok(cache) = app.path().app_cache_dir() {
            let ids = item_ids.into_iter().collect();
            let _ = tokio::task::spawn_blocking(move || {
                for dir in [super::storage::THUMBNAILS_DIR, super::storage::PREVIEWS_DIR] {
                    super::storage::remove_item_thumbnails(&cache.join(dir), &ids);
                }
                let playback = cache.join(super::storage::PLAYBACK_DIR);
                for path in &paths {
                    super::playback::remove_cached_remux(&playback, Path::new(path));
                }
            })
            .await;
        }
    }
    // Hiding changes every catalog-wide count (the stats query ignores hidden
    // rows), so refresh them here rather than waiting for the next scan.
    if changed > 0 {
        let _ = app.emit(super::LIBRARY_COUNTS_CHANGED, ());
    }
    Ok(())
}

/// Set the star rating (0-5) on media items. Pass 0 to unrate.
#[tauri::command]
pub async fn set_rating(
    item_ids: Vec<String>,
    rating: i32,
    catalog: State<'_, crate::Catalog>,
) -> Result<(), CommandError> {
    let db = super::get_db(&catalog)?;
    sqlx::query("UPDATE media_items SET rating = ?, updated_at = ? WHERE id IN (SELECT value FROM json_each(?))")
        .bind(rating)
        .bind(super::now_ms())
        .bind(ids_json(&item_ids))
        .execute(&db)
        .await?;
    Ok(())
}

/// Set the color label on media items. Valid values: red, yellow, green,
/// blue, purple. Pass null (or empty string) to clear.
#[tauri::command]
pub async fn set_color_label(
    item_ids: Vec<String>,
    color_label: Option<String>,
    catalog: State<'_, crate::Catalog>,
) -> Result<(), CommandError> {
    let db = super::get_db(&catalog)?;
    apply_color_label(&db, &item_ids, color_label).await
}

/// Core implementation of `set_color_label`, extracted so it can be tested
/// against an in-memory database without a Tauri `State`.
///
/// `None` and an empty string both write NULL: the inspector's "none" option and
/// clearing an existing label are the same operation, and both must store an
/// absent value rather than leaving the old one behind.
pub async fn apply_color_label(
    db: &SqlitePool,
    item_ids: &[String],
    color_label: Option<String>,
) -> Result<(), CommandError> {
    let color_label = color_label.filter(|value| !value.is_empty());
    sqlx::query("UPDATE media_items SET color_label = ?, updated_at = ? WHERE id IN (SELECT value FROM json_each(?))")
        .bind(color_label)
        .bind(super::now_ms())
        .bind(ids_json(item_ids))
        .execute(db)
        .await?;
    Ok(())
}

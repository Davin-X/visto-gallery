//! Edit version history: snapshots of a photo's recipe that can be restored.

use crate::errors::CommandError;
use serde::Serialize;
use sqlx::{Row, SqlitePool};
use tauri::State;
use ts_rs::TS;

/// Oldest versions beyond this are dropped.
const KEPT: i64 = 20;

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct EditVersion {
    pub id: i64,
    #[ts(type = "EditValues")]
    pub edits: serde_json::Value,
    #[ts(type = "CropState | null")]
    pub crop: Option<serde_json::Value>,
    pub created_at: i64,
    /// The file has changed since, so these adjustments were made on other pixels.
    pub stale: bool,
}

#[tauri::command]
pub async fn save_edit_version(
    media_id: String,
    edits: serde_json::Value,
    crop: Option<serde_json::Value>,
    catalog: State<'_, crate::Catalog>,
) -> Result<(), CommandError> {
    let db = super::get_db(&catalog)?;
    record(&db, &media_id, &edits, crop.as_ref()).await
}

#[tauri::command]
pub async fn list_edit_versions(
    media_id: String,
    catalog: State<'_, crate::Catalog>,
) -> Result<Vec<EditVersion>, CommandError> {
    let db = super::get_db(&catalog)?;
    list(&db, &media_id).await
}

/// Add a version unless it repeats the newest one.
async fn record(
    db: &SqlitePool,
    media_id: &str,
    edits: &serde_json::Value,
    crop: Option<&serde_json::Value>,
) -> Result<(), CommandError> {
    let edits = serde_json::to_string(edits)?;
    let crop = crop.map(serde_json::to_string).transpose()?;
    sqlx::query(
        "INSERT INTO edit_versions (media_id, edits, crop, media_size, created_at) \
         SELECT m.id, ?2, ?3, m.size, ?4 FROM media_items m WHERE m.id = ?1 AND NOT EXISTS ( \
             SELECT 1 FROM edit_versions v \
             WHERE v.id = (SELECT MAX(id) FROM edit_versions WHERE media_id = ?1) \
               AND v.edits = ?2 AND v.crop IS ?3 AND v.media_size = m.size)",
    )
    .bind(media_id)
    .bind(edits)
    .bind(crop)
    .bind(crate::clock::now_millis())
    .execute(db)
    .await?;
    sqlx::query(
        "DELETE FROM edit_versions WHERE media_id = ?1 AND id NOT IN ( \
             SELECT id FROM edit_versions WHERE media_id = ?1 ORDER BY id DESC LIMIT ?2)",
    )
    .bind(media_id)
    .bind(KEPT)
    .execute(db)
    .await?;
    Ok(())
}

async fn list(db: &SqlitePool, media_id: &str) -> Result<Vec<EditVersion>, CommandError> {
    let rows = sqlx::query(
        "SELECT v.id, v.edits, v.crop, v.created_at, v.media_size != m.size AS stale \
         FROM edit_versions v JOIN media_items m ON m.id = v.media_id \
         WHERE v.media_id = ? ORDER BY v.id DESC",
    )
    .bind(media_id)
    .fetch_all(db)
    .await?;
    rows.iter()
        .map(|row| {
            let crop: Option<String> = row.get("crop");
            Ok(EditVersion {
                id: row.get("id"),
                edits: serde_json::from_str(&row.get::<String, _>("edits"))?,
                crop: crop.as_deref().map(serde_json::from_str).transpose()?,
                created_at: row.get("created_at"),
                stale: row.get("stale"),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn skips_repeats_caps_history_and_flags_changed_files() {
        let db = SqlitePool::connect("sqlite::memory:").await.unwrap();
        for statement in [
            "CREATE TABLE media_items (id TEXT PRIMARY KEY, size INTEGER NOT NULL)",
            "CREATE TABLE edit_versions (id INTEGER PRIMARY KEY AUTOINCREMENT, media_id TEXT, edits TEXT, crop TEXT, media_size INTEGER, created_at INTEGER)",
            "INSERT INTO media_items VALUES ('a', 10)",
        ] {
            sqlx::query(statement).execute(&db).await.unwrap();
        }
        let edit = |n: i64| serde_json::json!({ "exposure": n });

        record(&db, "a", &edit(1), None).await.unwrap();
        record(&db, "a", &edit(1), None).await.unwrap();
        assert_eq!(list(&db, "a").await.unwrap().len(), 1);

        for n in 2..=25 {
            record(&db, "a", &edit(n), None).await.unwrap();
        }
        let versions = list(&db, "a").await.unwrap();
        assert_eq!(versions.len(), KEPT as usize);
        assert_eq!(versions[0].edits, edit(25));
        assert!(!versions[0].stale);

        sqlx::query("UPDATE media_items SET size = 11")
            .execute(&db)
            .await
            .unwrap();
        assert!(list(&db, "a").await.unwrap()[0].stale);
    }
}

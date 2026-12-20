//! Video length, read once per file so Smart Albums can filter on it.

use crate::errors::CommandError;
use sqlx::SqlitePool;
use std::path::Path;

/// Fill `duration_ms` for every video not yet read. Unreadable files store 0 so
/// they are not opened again on the next scan.
pub(crate) async fn backfill_durations(db: &SqlitePool) -> Result<(), CommandError> {
    let pending: Vec<(String, String)> = sqlx::query_as(
        "SELECT id, path FROM media_items WHERE kind = 'video' AND duration_ms IS NULL",
    )
    .fetch_all(db)
    .await?;
    for chunk in pending.chunks(100) {
        let chunk = chunk.to_vec();
        let read = tokio::task::spawn_blocking(move || {
            chunk
                .into_iter()
                // A missing file (offline drive) stays NULL and is tried later.
                .filter(|(_, path)| Path::new(path).is_file())
                .map(|(id, path)| {
                    let ms = crate::media_dimensions::movie_duration_ms(Path::new(&path));
                    (id, ms.unwrap_or(0))
                })
                .collect::<Vec<_>>()
        })
        .await
        .map_err(|e| CommandError::internal(format!("Duration worker failed: {e}")))?;
        for (id, ms) in read {
            sqlx::query("UPDATE media_items SET duration_ms = ? WHERE id = ?")
                .bind(ms)
                .bind(id)
                .execute(db)
                .await?;
        }
    }
    Ok(())
}

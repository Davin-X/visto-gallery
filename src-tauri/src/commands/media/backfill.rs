use super::*;

pub(super) async fn run_backfill_metadata(db: &sqlx::SqlitePool) -> Result<i64, CommandError> {
    let rows: Vec<(String, String)> = sqlx::query_as(
        "SELECT id, path FROM media_items WHERE captured_at IS NULL OR camera IS NULL OR sha256 IS NULL",
    )
    .fetch_all(db)
    .await
    ?;

    let mut updated = 0i64;
    for (id, path) in rows {
        let path_buf = std::path::PathBuf::from(&path);
        let exif_path = path_buf.clone();
        let (exif, sidecar) = tokio::task::spawn_blocking(move || {
            let sidecar = crate::commands::sidecar_location(&exif_path);
            (extract_exif(&exif_path), sidecar)
        })
        .await?;
        // A location the sidecar sets or clears replaces the stored one; the file's only fills gaps.
        let (latitude, longitude) = sidecar
            .unwrap_or_else(|| exif.latitude.zip(exif.longitude))
            .unzip();
        if exif.metadata_error.is_some() && exif.captured_at.is_none() && exif.camera.is_none() {
            continue;
        }
        // Compute SHA-256 only when it's missing; skip if file is unreadable.
        let sha256 = if path_buf.exists() {
            tokio::task::spawn_blocking(move || compute_sha256(&path_buf)).await?
        } else {
            None
        };
        sqlx::query(
            "UPDATE media_items SET captured_at = COALESCE(?, captured_at), camera = COALESCE(?, camera), lens = COALESCE(?, lens), exposure = COALESCE(?, exposure), iso = COALESCE(?, iso), latitude = CASE WHEN ? THEN ? ELSE COALESCE(?, latitude) END, longitude = CASE WHEN ? THEN ? ELSE COALESCE(?, longitude) END, sha256 = COALESCE(?, sha256), updated_at = ? WHERE id = ?",
        )
        .bind(exif.captured_at)
        .bind(&exif.camera)
        .bind(&exif.lens)
        .bind(&exif.exposure)
        .bind(exif.iso)
        .bind(sidecar.is_some())
        .bind(latitude)
        .bind(latitude)
        .bind(sidecar.is_some())
        .bind(longitude)
        .bind(longitude)
        .bind(&sha256)
        .bind(super::now_ms())
        .bind(&id)
        .execute(db)
        .await
        ?;
        updated += 1;
    }
    Ok(updated)
}

/// Compute the SHA-256 digest of a file's contents as a hex string.
/// Used during backfill to populate `sha256` for items that lack it.
pub(crate) fn compute_sha256(path: &std::path::Path) -> Option<String> {
    use std::io::Read;
    let mut file = std::fs::File::open(path).ok()?;
    let mut ctx = ring::digest::Context::new(&ring::digest::SHA256);
    let mut buf = [0u8; 1024 * 1024]; // 1 MiB buffer
    loop {
        let n = file.read(&mut buf).ok()?;
        if n == 0 {
            break;
        }
        ctx.update(&buf[..n]);
    }
    Some(hex::encode(ctx.finish()))
}

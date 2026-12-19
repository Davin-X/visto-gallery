use super::DuplicateGroup;
use super::MediaItem;
use crate::errors::CommandError;
use serde_json::json;
use std::collections::HashMap;
use std::io::{Read, Seek};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tauri::{Emitter, State, Window};

#[tauri::command]
pub async fn list_trash_history(
    catalog: State<'_, crate::Catalog>,
) -> Result<Vec<super::TrashHistoryItem>, CommandError> {
    let db = super::get_db(&catalog)?;
    super::trash_history(&db).await
}

#[tauri::command]
pub async fn cancel_find_duplicates(state: State<'_, crate::AppState>) -> Result<(), CommandError> {
    state.duplicate_cancel.cancel_all();
    Ok(())
}

/// The catalog rows a scan may compare. `scope` restricts it to one folder and
/// everything under it, so cleaning up a single shoot never pairs its files
/// with copies elsewhere in the catalog.
///
/// The match is on the folder boundary (`/shoot/` does not cover
/// `/shoot-2024/`), and a scope the catalog has nothing under simply yields no
/// candidates rather than falling back to the whole library.
async fn catalog_items(
    db: &sqlx::SqlitePool,
    scope: Option<&str>,
) -> Result<Vec<MediaItem>, CommandError> {
    let scope = scope.map(str::trim).filter(|value| !value.is_empty());
    let items = match scope {
        // "/" is the only path with nothing to strip; everything under it is
        // inside the scope.
        Some("/") => {
            sqlx::query_as::<_, MediaItem>(
                "SELECT * FROM media_items WHERE substr(path, 1, 1) = '/'",
            )
            .fetch_all(db)
            .await?
        }
        Some(folder) => {
            let folder = folder.trim_end_matches('/');
            sqlx::query_as::<_, MediaItem>(
                "SELECT * FROM media_items WHERE substr(path, 1, length(?) + 1) = ? || '/'",
            )
            .bind(folder)
            .bind(folder)
            .fetch_all(db)
            .await?
        }
        None => {
            sqlx::query_as::<_, MediaItem>("SELECT * FROM media_items")
                .fetch_all(db)
                .await?
        }
    };
    Ok(items)
}

#[tauri::command]
pub async fn find_duplicates(
    catalog: State<'_, crate::Catalog>,
    state: State<'_, crate::AppState>,
    window: Window,
    // Optional library folder to scan on its own; absent means the whole
    // catalog, which is what earlier callers expect.
    scope: Option<String>,
) -> Result<Vec<DuplicateGroup>, CommandError> {
    // This scan's own flag: another duplicate scan cannot clear it, and a
    // Cancel only reaches the scans that were running when it arrived.
    let cancel = state.duplicate_cancel.start();
    let cancel_flag = cancel.flag();
    let db = super::get_db(&catalog)?;

    // Load the catalog (hidden items included — a duplicate doesn't stop being
    // one just because it was hidden), narrowed to the chosen folder when one
    // was given.
    let mut items = catalog_items(&db, scope.as_deref()).await?;

    // Only files that share a size with at least one other file can be exact
    // duplicates, so hash only those — this keeps a full-library scan cheap.
    let mut size_counts: HashMap<i64, usize> = HashMap::new();
    for item in &items {
        *size_counts.entry(item.size).or_insert(0) += 1;
    }

    let candidates: Vec<usize> = items
        .iter()
        .enumerate()
        .filter(|(_, item)| size_counts.get(&item.size).copied().unwrap_or(0) > 1)
        .map(|(index, _)| index)
        .collect();

    // Emit initial progress for fingerprinting phase
    let _ = window.emit(
        "import-progress",
        json!({
            "phase": "hashing",
            "processed": 0,
            "total": candidates.len(),
            "currentFile": "Computing quick fingerprints…",
        }),
    );

    // Phase 1: Quick fingerprint (first 64KB + size) for all candidates.
    // Run in parallel batches to avoid blocking the executor.
    let mut quick_fingerprints: Vec<(usize, String)> = Vec::with_capacity(candidates.len());
    // Store prefixes for reuse in full hash phase (across all batches)
    let mut quick_prefixes: HashMap<usize, Vec<u8>> = HashMap::new();
    const FINGERPRINT_BATCH: usize = 50;
    for chunk in candidates.chunks(FINGERPRINT_BATCH) {
        if cancel.is_cancelled() {
            break;
        }
        // Process batch in blocking pool to avoid blocking executor
        let paths: Vec<(usize, String, u64)> = chunk
            .iter()
            .map(|&index| {
                let item = &items[index];
                (index, item.path.clone(), item.size as u64)
            })
            .collect();
        let fps = tokio::task::spawn_blocking(move || {
            paths
                .into_iter()
                .filter_map(|(index, path, size)| {
                    compute_quick_fingerprint(&path, size).map(|(fp, prefix)| (index, fp, prefix))
                })
                .collect::<Vec<_>>()
        })
        .await
        .map_err(|e| CommandError::internal(format!("Fingerprint task failed: {e}")))?;

        for (index, fp, prefix) in fps {
            quick_fingerprints.push((index, fp));
            quick_prefixes.insert(index, prefix);
        }

        let _ = window.emit(
            "import-progress",
            json!({
                "phase": "hashing",
                "processed": quick_fingerprints.len(),
                "total": candidates.len(),
                "currentFile": "Computing quick fingerprints…",
            }),
        );
        tokio::task::yield_now().await;
    }

    // Group by quick fingerprint. Only groups with >1 member need full SHA-256.
    let mut fp_groups: HashMap<String, Vec<usize>> = HashMap::new();
    for (index, fp) in quick_fingerprints {
        fp_groups.entry(fp).or_default().push(index);
    }

    let full_hash_candidates: Vec<usize> = fp_groups
        .into_iter()
        .filter(|(_, v)| v.len() > 1)
        .flat_map(|(_, v)| v)
        .collect();

    // Phase 2: Full SHA-256 only for files that share a quick fingerprint.
    // Hashing is CPU/IO-bound and already runs in spawn_blocking; process
    // sequentially to avoid spawning thousands of queued tasks and starving the
    // UI/runtime.
    let _ = window.emit(
        "import-progress",
        json!({
            "phase": "hashing",
            "processed": 0,
            "total": full_hash_candidates.len(),
            "currentFile": "Computing full SHA-256…",
        }),
    );

    let total = full_hash_candidates.len() as u64;
    let quick_prefixes = Arc::new(quick_prefixes);
    let bytes_completed = Arc::new(AtomicU64::new(0));
    let mut hash_updates: Vec<(String, String)> = Vec::with_capacity(full_hash_candidates.len());
    let mut processed = 0u64;
    let mut last_emit = std::time::Instant::now();

    for &index in &full_hash_candidates {
        if cancel.is_cancelled() {
            break;
        }
        let path = items[index].path.clone();
        let name = items[index].name.clone();
        let size = items[index].size.max(0) as u64;
        let id = items[index].id.clone();
        let window_clone = window.clone();
        let prefixes = quick_prefixes.clone();
        let shared_bytes = bytes_completed.clone();
        let prefix = prefixes.get(&index).cloned();

        let hash_flag = cancel_flag.clone();
        let hash = tokio::task::spawn_blocking(move || {
            hash_file_content(
                path,
                name,
                size,
                0,
                1,
                1,
                window_clone,
                prefix,
                shared_bytes,
                hash_flag,
            )
        })
        .await
        .ok()
        .flatten();

        if cancel.is_cancelled() {
            break;
        }
        processed += 1;
        if let Some(hash) = hash {
            hash_updates.push((id.clone(), hash.clone()));
            items[index].sha256 = Some(hash);
        }

        let should_emit =
            processed == total || last_emit.elapsed() >= std::time::Duration::from_millis(250);
        if should_emit {
            let total_bytes = bytes_completed.load(Ordering::Relaxed);
            let _ = window.emit(
                "import-progress",
                json!({
                    "phase": "hashing",
                    "processed": processed,
                    "total": total,
                    "currentFile": "Computing full SHA-256…",
                    "bytesProcessed": total_bytes,
                    "bytesTotal": 0,
                }),
            );
            last_emit = std::time::Instant::now();
        }
        tokio::task::yield_now().await;
    }

    // Persist newly computed hashes in one transaction. This avoids a durable
    // SQLite commit for every candidate while retaining each per-file hash.
    if !hash_updates.is_empty() {
        let mut transaction = db.begin().await?;
        for (id, hash) in hash_updates {
            sqlx::query("UPDATE media_items SET sha256 = ? WHERE id = ?")
                .bind(hash)
                .bind(id)
                .execute(&mut *transaction)
                .await?;
        }
        transaction.commit().await?;
    }

    // Group by content hash.
    let mut groups_map: HashMap<String, Vec<MediaItem>> = HashMap::new();
    for item in items {
        if let Some(hash) = item.sha256.clone().filter(|h| !h.is_empty()) {
            groups_map.entry(hash).or_default().push(item);
        }
    }

    let mut groups: Vec<DuplicateGroup> = groups_map
        .into_iter()
        .filter(|(_, v)| v.len() > 1)
        .map(|(hash, items)| DuplicateGroup {
            id: hash.clone(),
            sha256: hash,
            size: items.first().map(|i| i.size).unwrap_or(0),
            items,
        })
        .collect();

    // Largest duplicate groups first.
    groups.sort_by(|a, b| b.items.len().cmp(&a.items.len()).then(b.size.cmp(&a.size)));

    Ok(groups)
}

/// Two-phase duplicate detection:
/// 1. Quick fingerprint: first 64KB + file size — O(1) per file
/// 2. Full SHA-256 only for files that share a quick fingerprint.
///
/// This avoids reading entire multi-GB video files unless they actually
/// have a matching prefix + size, which is extremely rare.
fn compute_quick_fingerprint(path: &str, size: u64) -> Option<(String, Vec<u8>)> {
    use std::io::Read;
    let mut file = std::fs::File::open(path).ok()?;
    let mut buf = [0u8; 64 * 1024];
    let n = file.read(&mut buf).ok()?;
    if n == 0 && size > 0 {
        return None;
    }
    // Hash the first 64KB + file size.
    let mut ctx = ring::digest::Context::new(&ring::digest::SHA256);
    ctx.update(&buf[..n]);
    ctx.update(&size.to_le_bytes());
    let fingerprint = hex::encode(ctx.finish().as_ref());
    // Return both fingerprint AND the prefix bytes for reuse in full hash
    Some((fingerprint, buf[..n].to_vec()))
}

/// Full SHA-256 for a single file. All blocking I/O and CPU-intensive
/// hashing happens on the calling thread; the caller is expected to invoke
/// this inside `tokio::task::spawn_blocking` so the tokio executor stays free
/// to process Tauri/frontend events. Accepts an optional prefix (first 64KB)
/// from the quick fingerprint phase to avoid re-reading the beginning of the file.
#[allow(clippy::too_many_arguments)]
fn hash_file_content(
    path: String,
    name: String,
    file_size: u64,
    _bytes_before_file: u64,
    file_number: u64,
    total_files: u64,
    window: Window,
    prefix: Option<Vec<u8>>,
    shared_bytes: Arc<AtomicU64>,
    cancel: Arc<std::sync::atomic::AtomicBool>,
) -> Option<String> {
    let mut file = match std::fs::File::open(&path) {
        Ok(f) => f,
        Err(_) => return None,
    };
    let mut ctx = ring::digest::Context::new(&ring::digest::SHA256);

    // If we have a prefix from quick fingerprint, use it and skip those bytes
    if let Some(prefix) = &prefix {
        ctx.update(prefix);
        let _ = file
            .seek(std::io::SeekFrom::Start(prefix.len() as u64))
            .ok();
    }

    // 1MB buffer for sequential throughput on SSD/NVMe.
    let mut buf = vec![0u8; 1024 * 1024];
    let mut file_bytes = 0u64;
    let mut last_reported_bytes = 0u64;
    let mut last_reported_at = std::time::Instant::now();

    loop {
        if cancel.load(Ordering::SeqCst) {
            return None;
        }
        let n = match file.read(&mut buf) {
            Ok(n) => n,
            Err(_) => break,
        };
        if n == 0 {
            break;
        }

        // CPU-intensive SHA-256 update happens here on the blocking pool.
        ctx.update(&buf[..n]);
        file_bytes = file_bytes.saturating_add(n as u64);
        shared_bytes.fetch_add(n as u64, Ordering::Relaxed);

        let should_report = file_bytes.saturating_sub(last_reported_bytes) >= 128 * 1024 * 1024
            || last_reported_at.elapsed() >= std::time::Duration::from_millis(500);
        if should_report {
            let _ = window.emit(
                "import-progress",
                json!({
                    "phase": "hashing",
                    "processed": file_number.saturating_sub(1),
                    "total": total_files,
                    "filesProcessed": file_number.saturating_sub(1),
                    "filesTotal": total_files,
                    "bytesProcessed": shared_bytes.load(Ordering::Relaxed),
                    "bytesTotal": 0,
                    "currentFile": &name,
                    "currentFileBytes": file_bytes,
                    "currentFileSize": file_size,
                }),
            );
            last_reported_bytes = file_bytes;
            last_reported_at = std::time::Instant::now();
        }
    }

    if cancel.load(Ordering::SeqCst) {
        return None;
    }

    Some(hex::encode(ctx.finish().as_ref()))
}

#[cfg(test)]
mod tests {
    use super::catalog_items;
    use sqlx::sqlite::SqlitePoolOptions;

    async fn scan_db() -> sqlx::SqlitePool {
        let db = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open in-memory duplicate database");
        sqlx::query(
            "CREATE TABLE media_items (id TEXT PRIMARY KEY, path TEXT NOT NULL, name TEXT NOT NULL, extension TEXT NOT NULL, kind TEXT NOT NULL, size INTEGER NOT NULL, modified_at INTEGER NOT NULL, captured_at INTEGER, width INTEGER, height INTEGER, camera TEXT, lens TEXT, exposure TEXT, iso INTEGER, latitude REAL, longitude REAL, sha256 TEXT, favorite INTEGER NOT NULL DEFAULT 0, hidden INTEGER NOT NULL DEFAULT 0, is_animated INTEGER NOT NULL DEFAULT 0, content_signature TEXT, import_session_id TEXT, created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL, rating INTEGER, color_label TEXT)",
        )
        .execute(&db)
        .await
        .expect("create media table");
        db
    }

    async fn insert_item(db: &sqlx::SqlitePool, path: &str) {
        let name = path.rsplit('/').next().unwrap_or(path);
        sqlx::query(
            "INSERT INTO media_items (id, path, name, extension, kind, size, modified_at, created_at, updated_at) VALUES (?, ?, ?, 'jpg', 'photo', 10, 1, 1, 1)",
        )
        .bind(path)
        .bind(path)
        .bind(name)
        .execute(db)
        .await
        .expect("insert media row");
    }

    #[tokio::test]
    async fn a_scope_only_returns_files_inside_that_folder() {
        let db = scan_db().await;
        for path in [
            "/shoots/rain/a.jpg",
            "/shoots/rain/sub/b.jpg",
            "/shoots/rain-2024/c.jpg",
            "/other/d.jpg",
        ] {
            insert_item(&db, path).await;
        }

        // A trailing slash and a subfolder both belong to the scope; a sibling
        // folder whose name merely starts the same way does not.
        let mut paths: Vec<String> = catalog_items(&db, Some("/shoots/rain/"))
            .await
            .expect("scoped catalog query")
            .into_iter()
            .map(|item| item.path)
            .collect();
        paths.sort();
        assert_eq!(paths, ["/shoots/rain/a.jpg", "/shoots/rain/sub/b.jpg"]);
    }

    #[tokio::test]
    async fn no_scope_and_blank_scope_still_scan_the_whole_catalog() {
        let db = scan_db().await;
        for path in ["/shoots/rain/a.jpg", "/other/b.jpg"] {
            insert_item(&db, path).await;
        }

        let all = catalog_items(&db, None).await.expect("unscoped query");
        assert_eq!(all.len(), 2);
        let blank = catalog_items(&db, Some("   ")).await.expect("blank scope");
        assert_eq!(blank.len(), 2);
        let missing = catalog_items(&db, Some("/nowhere"))
            .await
            .expect("missing scope");
        assert!(missing.is_empty(), "out-of-catalog scope must not widen");
    }
}

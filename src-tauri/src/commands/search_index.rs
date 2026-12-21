//! Opt-in subject and text search: Apple Vision reads each photo on this Mac,
//! and library search matches what it found. Off by default; turning it off
//! deletes everything it stored.

use crate::errors::CommandError;
use crate::AppState;
use serde::Serialize;
use sqlx::{Row, SqlitePool};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use tauri::State;
use ts_rs::TS;

const ENABLED_KEY: &str = "search_index_enabled";

#[derive(Debug, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct SearchIndexStatus {
    pub supported: bool,
    pub enabled: bool,
    pub running: bool,
    /// Photos already looked at, including the unreadable ones.
    pub indexed: u32,
    pub total: u32,
    pub failed: u32,
}

/// What recognition found: (words in the picture, subjects).
type Found = (String, String);

async fn enabled(db: &SqlitePool) -> Result<bool, CommandError> {
    let value: Option<String> = sqlx::query_scalar("SELECT value FROM settings WHERE key = ?")
        .bind(ENABLED_KEY)
        .fetch_optional(db)
        .await?;
    Ok(value.as_deref() == Some("true"))
}

async fn set_enabled(db: &SqlitePool, value: bool) -> Result<(), CommandError> {
    sqlx::query("INSERT OR REPLACE INTO settings (key, value) VALUES (?, ?)")
        .bind(ENABLED_KEY)
        .bind(value.to_string())
        .execute(db)
        .await?;
    if !value {
        sqlx::query("DELETE FROM media_search_index")
            .execute(db)
            .await?;
    }
    Ok(())
}

async fn counts(db: &SqlitePool) -> Result<(u32, u32, u32), CommandError> {
    let row = sqlx::query(
        "SELECT COUNT(*) AS total, COUNT(s.media_id) AS indexed, \
         COALESCE(SUM(s.failed), 0) AS failed \
         FROM media_items m LEFT JOIN media_search_index s \
         ON s.media_id = m.id AND s.media_size = m.size \
         WHERE m.kind != 'video' AND m.hidden = 0",
    )
    .fetch_one(db)
    .await?;
    let count = |name| row.get::<i64, _>(name).max(0) as u32;
    Ok((count("indexed"), count("total"), count("failed")))
}

/// Index every photo that still needs it, one at a time, saving as it goes so
/// a stop keeps the progress. Unreachable files are left for a later run.
async fn index_pending(
    db: &SqlitePool,
    cancel: &AtomicBool,
    recognise: fn(&Path) -> Result<Found, String>,
) -> Result<(), CommandError> {
    let pending: Vec<(String, String, i64)> = sqlx::query_as(
        "SELECT m.id, m.path, m.size FROM media_items m \
         WHERE m.kind != 'video' AND m.hidden = 0 AND NOT EXISTS \
         (SELECT 1 FROM media_search_index s WHERE s.media_id = m.id AND s.media_size = m.size)",
    )
    .fetch_all(db)
    .await?;
    for (id, path, size) in pending {
        if cancel.load(Ordering::SeqCst) {
            break;
        }
        let path = PathBuf::from(path);
        if !path.is_file() {
            continue;
        }
        let found = tokio::task::spawn_blocking(move || recognise(&path))
            .await
            .unwrap_or_else(|e| Err(e.to_string()));
        let failed = found.is_err();
        let (text, labels) = found.unwrap_or_default();
        // Check opt-in and row existence in the same statement so opting out or
        // deleting a photo mid-run skips it without aborting the loop.
        save_entry(db, &id, &text, &labels, failed, size).await?;
    }
    Ok(())
}

async fn save_entry(
    db: &SqlitePool,
    id: &str,
    text: &str,
    labels: &str,
    failed: bool,
    size: i64,
) -> Result<(), CommandError> {
    sqlx::query(
        "INSERT OR REPLACE INTO media_search_index (media_id, text, labels, failed, media_size) \
         SELECT m.id, ?2, ?3, ?4, ?5 FROM media_items m \
         WHERE m.id = ?1 AND EXISTS \
         (SELECT 1 FROM settings WHERE key = ?6 AND value = 'true')",
    )
    .bind(id)
    .bind(text)
    .bind(labels)
    .bind(failed)
    .bind(size)
    .bind(ENABLED_KEY)
    .execute(db)
    .await?;
    Ok(())
}

async fn status(db: &SqlitePool, state: &AppState) -> Result<SearchIndexStatus, CommandError> {
    let (indexed, total, failed) = counts(db).await?;
    Ok(SearchIndexStatus {
        supported: cfg!(target_os = "macos"),
        enabled: enabled(db).await?,
        running: state.search_index_running.try_lock().is_err(),
        indexed,
        total,
        failed,
    })
}

#[tauri::command]
pub async fn search_index_status(
    catalog: State<'_, crate::Catalog>,
    state: State<'_, AppState>,
) -> Result<SearchIndexStatus, CommandError> {
    status(&super::get_db(&catalog)?, &state).await
}

#[tauri::command]
pub async fn set_search_index_enabled(
    enabled: bool,
    catalog: State<'_, crate::Catalog>,
    state: State<'_, AppState>,
) -> Result<(), CommandError> {
    let db = super::get_db(&catalog)?;
    if !enabled {
        state.search_index_cancel.cancel_all();
    }
    set_enabled(&db, enabled).await
}

/// Runs until the index is up to date or cancelled. A second call while one is
/// running returns at once.
// shortcut: runs only when asked from Settings; new imports wait for the next
// run. Start it after imports if people forget.
#[tauri::command]
pub async fn build_search_index(
    catalog: State<'_, crate::Catalog>,
    state: State<'_, AppState>,
) -> Result<(), CommandError> {
    let db = super::get_db(&catalog)?;
    let Ok(_running) = state.search_index_running.try_lock() else {
        return Ok(());
    };
    if !cfg!(target_os = "macos") || !enabled(&db).await? {
        return Ok(());
    }
    let token = state.search_index_cancel.start();
    index_pending(&db, &token.flag(), vision::recognise).await
}

#[tauri::command]
pub async fn cancel_search_index(state: State<'_, AppState>) -> Result<(), CommandError> {
    state.search_index_cancel.cancel_all();
    Ok(())
}

#[cfg(target_os = "macos")]
mod vision {
    use super::Found;
    use objc2::rc::{autoreleasepool, Retained};
    use objc2::AnyThread;
    use objc2_foundation::{NSArray, NSDictionary, NSString, NSURL};
    use objc2_vision::{
        VNClassifyImageRequest, VNImageRequestHandler, VNRecognizeTextRequest, VNRequest,
    };
    use std::path::Path;

    pub(super) fn recognise(path: &Path) -> Result<Found, String> {
        // Drained per photo, so a long run does not pile up image memory.
        autoreleasepool(|_| {
            let url = NSURL::fileURLWithPath(&NSString::from_str(&path.to_string_lossy()));
            let read = VNRecognizeTextRequest::new();
            // SAFETY: plain Vision calls on objects created here; the options
            // dictionary is empty and results are only read after perform.
            unsafe {
                let classify = VNClassifyImageRequest::new();
                let handler = VNImageRequestHandler::initWithURL_options(
                    VNImageRequestHandler::alloc(),
                    &url,
                    &NSDictionary::new(),
                );
                let requests: [Retained<VNRequest>; 2] = [
                    Retained::into_super(Retained::into_super(read.clone())),
                    Retained::into_super(Retained::into_super(classify.clone())),
                ];
                handler
                    .performRequests_error(&NSArray::from_retained_slice(&requests))
                    .map_err(|e| e.localizedDescription().to_string())?;
                let text: Vec<String> = read
                    .results()
                    .map(|found| {
                        found
                            .iter()
                            .filter_map(|line| line.topCandidates(1).firstObject())
                            .map(|best| best.string().to_string())
                            .collect()
                    })
                    .unwrap_or_default();
                let labels: Vec<String> = classify
                    .results()
                    .map(|found| {
                        found
                            .iter()
                            // Apple's recommended way to keep only confident labels.
                            .filter(|label| label.hasMinimumRecall_forPrecision(0.01, 0.9))
                            .map(|label| label.identifier().to_string().replace('_', " "))
                            .collect()
                    })
                    .unwrap_or_default();
                Ok((text.join("\n"), labels.join(", ")))
            }
        })
    }
}

#[cfg(not(target_os = "macos"))]
mod vision {
    use super::Found;
    use std::path::Path;

    pub(super) fn recognise(_path: &Path) -> Result<Found, String> {
        Err("Text and subject search needs macOS.".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn indexes_only_when_opted_in_and_forgets_on_opt_out() {
        // Any file that exists: the fake recogniser never opens it.
        let photo = Path::new(env!("CARGO_MANIFEST_DIR")).join("Cargo.toml");
        let db = sqlx::SqlitePool::connect("sqlite::memory:")
            .await
            .expect("db");
        sqlx::migrate!().run(&db).await.expect("migrate");
        for (id, path, hidden) in [
            ("a", photo.to_string_lossy().into_owned(), 0),
            ("gone", "/not/mounted.jpg".to_string(), 0),
            ("secret", format!("{}.h", photo.display()), 1),
        ] {
            sqlx::query(
                "INSERT INTO media_items (id, path, name, extension, kind, size, modified_at, hidden, created_at, updated_at) \
                 VALUES (?, ?, ?, 'jpg', 'photo', 1, 0, ?, 0, 0)",
            )
            .bind(id)
            .bind(path)
            .bind(id)
            .bind(hidden)
            .execute(&db)
            .await
            .expect("insert");
        }
        let cancel = AtomicBool::new(false);
        let fake: fn(&Path) -> Result<Found, String> = |_| Ok(("menu".into(), "food".into()));

        index_pending(&db, &cancel, fake).await.expect("off");
        assert_eq!(counts(&db).await.expect("counts").0, 0, "not opted in");

        set_enabled(&db, true).await.expect("on");
        index_pending(&db, &cancel, fake).await.expect("run");
        assert_eq!(
            counts(&db).await.expect("counts"),
            (1, 2, 0),
            "the unreachable one is retried later, the hidden one is left out"
        );

        set_enabled(&db, false).await.expect("off again");
        assert_eq!(counts(&db).await.expect("counts").0, 0);
    }

    #[tokio::test]
    async fn skips_photo_deleted_while_being_indexed() {
        let db = sqlx::SqlitePool::connect("sqlite::memory:")
            .await
            .expect("db");
        sqlx::migrate!().run(&db).await.expect("migrate");
        set_enabled(&db, true).await.expect("on");
        save_entry(&db, "gone-mid-run", "text", "labels", false, 1)
            .await
            .expect("skip deleted row without FK error");
        assert_eq!(counts(&db).await.expect("counts"), (0, 0, 0));
    }
}

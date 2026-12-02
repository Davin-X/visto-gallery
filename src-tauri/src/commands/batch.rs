use super::*;
use crate::errors::CommandError;
use std::path::PathBuf;
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
pub async fn cancel_batch_export(state: State<'_, crate::AppState>) -> Result<(), CommandError> {
    state.batch_cancel.cancel_all();
    Ok(())
}

#[tauri::command]
pub async fn export_bytes(
    app: tauri::AppHandle,
    suggested_name: String,
    bytes: Vec<u8>,
    backup: Option<bool>,
) -> Result<String, CommandError> {
    use std::io::Write;

    // 1. User confirms destination via native dialog (no arbitrary path from frontend)
    let picked = app
        .dialog()
        .file()
        .set_file_name(&suggested_name)
        .add_filter("JPEG Image", &["jpg", "jpeg"])
        .add_filter("PNG Image", &["png"])
        .add_filter("WebP Image", &["webp"])
        .add_filter("All Images", &["jpg", "jpeg", "png", "webp"])
        .blocking_save_file()
        .ok_or_else(|| CommandError::new(ErrorCode::Cancelled, "Export cancelled by user"))?;

    let path = picked
        .into_path()
        .map_err(|e| CommandError::new(ErrorCode::Dialog, e.to_string()))?;

    // 2. Optional backup of existing file (only if user chose to replace).
    // Kept next to the photo (not moved/pruned) so a user who asked for a
    // backup can still find it; we avoid deleting unknown *.bak files.
    if backup.unwrap_or(false) && path.exists() {
        let bak = path.with_extension(format!(
            "{}.bak",
            path.extension().and_then(|s| s.to_str()).unwrap_or("bak")
        ));
        let _ = std::fs::copy(&path, &bak);
    }

    // 3. Atomic write: temp file next to destination, then rename. The guard
    // removes the temp file on any error (create/write/sync/rename).
    let mut guard =
        super::TempFileGuard::new(path.with_extension(format!("tmp-{}", uuid::Uuid::new_v4())));
    let mut file = std::fs::File::create(guard.path())?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    std::fs::rename(guard.path(), &path)?;
    guard.commit();

    Ok(path.to_string_lossy().into_owned())
}

#[cfg(test)]
mod thumbnail_cache_tests {
    use super::library::{prune_thumbnail_cache, thumbnail_cache_key};
    use std::collections::HashSet;
    use std::fs;
    use uuid::Uuid;

    #[test]
    fn requested_size_changes_cache_identity() {
        let small = thumbnail_cache_key("photo-1", 100, 2_000, 64, "photo", 78);
        let large = thumbnail_cache_key("photo-1", 100, 2_000, 1024, "photo", 78);

        assert_ne!(small, large);
        assert!(small.contains(":64:"));
        assert!(large.contains(":1024:"));
    }

    #[test]
    fn requested_quality_changes_cache_identity() {
        let standard = thumbnail_cache_key("photo-1", 100, 2_000, 128, "photo", 78);
        let high = thumbnail_cache_key("photo-1", 100, 2_000, 128, "photo", 92);
        let low = thumbnail_cache_key("photo-1", 100, 2_000, 128, "photo", 60);

        assert_ne!(standard, high);
        assert_ne!(standard, low);
        assert_ne!(high, low);
        assert!(standard.ends_with(":q78"));
        assert!(high.ends_with(":q92"));
    }

    #[test]
    fn video_thumbnail_cache_is_invalidated_for_frame_extraction() {
        let photo = thumbnail_cache_key("item-1", 100, 2_000, 128, "photo", 78);
        let video = thumbnail_cache_key("item-1", 100, 2_000, 128, "video", 78);

        assert_ne!(photo, video);
        assert!(photo.contains(":v1"));
        // v3 also invalidates the "No preview" placeholder cached for
        // containers QuickLook could not open (VP9/AV1 in MP4).
        assert!(video.contains(":v3"));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn large_sources_use_the_native_downsample_path() {
        let root =
            std::env::temp_dir().join(format!("visto-gallery-thumb-sips-test-{}", Uuid::new_v4()));
        fs::create_dir_all(&root).expect("create test dir");
        let source = root.join("source.png");
        image::RgbaImage::from_pixel(64, 32, image::Rgba([40, 90, 150, 255]))
            .save(&source)
            .expect("write source image");
        let destination = root.join("thumb.jpg");

        let (bytes, width, height) = super::generate_cached_thumbnail(
            source.to_str().expect("source path"),
            &destination,
            32,
            super::LARGE_THUMBNAIL_SOURCE_BYTES,
            78,
            "photo",
        )
        .expect("sips should create a thumbnail");

        assert!(!bytes.is_empty());
        assert!(width <= 32 && height <= 32);
        assert!(destination.exists());
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn prune_keeps_cache_within_budget() {
        let root =
            std::env::temp_dir().join(format!("visto-gallery-thumb-cache-test-{}", Uuid::new_v4()));
        fs::create_dir_all(&root).expect("create cache dir");
        for index in 0..3 {
            fs::write(root.join(format!("{index}.jpg")), [0_u8; 10]).expect("write cache file");
        }

        prune_thumbnail_cache(&root, 25);

        let total: u64 = fs::read_dir(&root)
            .expect("read cache dir")
            .flatten()
            .filter_map(|entry| entry.metadata().ok())
            .map(|metadata| metadata.len())
            .sum();
        assert!(total <= 25, "cache should be pruned below the budget");
        assert!(total > 0, "pruning should not remove everything");

        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn prune_sweeps_stale_cache_temps_even_under_budget() {
        let root =
            std::env::temp_dir().join(format!("visto-gallery-thumb-temp-test-{}", Uuid::new_v4()));
        fs::create_dir_all(&root).expect("create cache dir");
        let real = root.join("digest.jpg");
        let stale = root.join("digest.1111.tmp.jpg");
        let fresh = root.join("digest.2222.tmp.jpg");
        fs::write(&real, [0_u8; 10]).expect("write cache file");
        fs::write(&stale, [0_u8; 10]).expect("write stale temp");
        fs::write(&fresh, [0_u8; 10]).expect("write fresh temp");
        let old = std::time::SystemTime::now() - std::time::Duration::from_secs(2 * 60 * 60);
        std::fs::set_times(&stale, std::fs::FileTimes::new().set_modified(old))
            .expect("age the temp file");

        // The budget is not exceeded: only the stale temp may be removed.
        let (deleted, freed, failed) = prune_thumbnail_cache(&root, 1024);

        assert_eq!(deleted, 1, "the crashed writer's temp is swept");
        assert_eq!(freed, 10);
        assert_eq!(failed, 0);
        assert!(!stale.exists());
        assert!(fresh.exists(), "a fresh temp may still be mid-write");
        assert!(real.exists(), "real cache entries are untouched");

        fs::remove_dir_all(&root).ok();
    }

    #[tokio::test]
    async fn prune_missing_items_removes_deleted_files() {
        use super::{prune_missing_items, upsert_media_batch, MediaItem};
        use sqlx::sqlite::SqlitePoolOptions;

        let db = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open in-memory database");
        sqlx::query(
            "CREATE TABLE media_items (id TEXT PRIMARY KEY, path TEXT NOT NULL UNIQUE, name TEXT NOT NULL, title TEXT, extension TEXT NOT NULL, kind TEXT NOT NULL, size INTEGER NOT NULL, modified_at INTEGER NOT NULL, captured_at INTEGER, width INTEGER, height INTEGER, camera TEXT, lens TEXT, exposure TEXT, iso INTEGER, latitude REAL, longitude REAL, created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL, favorite INTEGER DEFAULT 0, hidden INTEGER DEFAULT 0, is_animated INTEGER NOT NULL DEFAULT 0, content_signature TEXT, sha256 TEXT, rating INTEGER, color_label TEXT)",
        )
        .execute(&db)
        .await
        .expect("create media_items");
        sqlx::query(
            "CREATE TABLE media_tags (media_id TEXT NOT NULL, tag_id TEXT NOT NULL, PRIMARY KEY (media_id, tag_id))",
        )
        .execute(&db)
        .await
        .expect("create media_tags");
        sqlx::query(
            "CREATE TABLE album_items (media_id TEXT NOT NULL, album_id TEXT NOT NULL, PRIMARY KEY (media_id, album_id))",
        )
        .execute(&db)
        .await
        .expect("create album_items");
        sqlx::query(
            "CREATE TABLE edit_backups (media_id TEXT PRIMARY KEY, original_path TEXT NOT NULL, backup_path TEXT NOT NULL, size INTEGER NOT NULL, sha256 TEXT, created_at INTEGER NOT NULL)",
        )
        .execute(&db)
        .await
        .expect("create edit_backups");

        let root =
            std::env::temp_dir().join(format!("visto-gallery-prune-test-{}", Uuid::new_v4()));
        fs::create_dir_all(&root).expect("create test dir");

        let file1 = root.join("photo1.jpg");
        let file2 = root.join("photo2.jpg");
        fs::write(&file1, b"fake jpeg").unwrap();
        fs::write(&file2, b"fake jpeg").unwrap();

        // Insert three items: two with existing files, one with a deleted file
        let item1 = MediaItem::new(
            file1.to_string_lossy().into_owned(),
            "photo1.jpg".into(),
            "jpg".into(),
            "photo".into(),
            9,
            1000,
        );
        let item2 = MediaItem::new(
            file2.to_string_lossy().into_owned(),
            "photo2.jpg".into(),
            "jpg".into(),
            "photo".into(),
            9,
            1000,
        );
        let deleted_path = root.join("deleted.jpg").to_string_lossy().into_owned();
        let item3 = MediaItem::new(
            deleted_path.clone(),
            "deleted.jpg".into(),
            "jpg".into(),
            "photo".into(),
            9,
            1000,
        );
        upsert_media_batch(
            &db,
            &[
                (item1.clone(), None, None),
                (item2.clone(), None, None),
                (item3.clone(), None, None),
            ],
        )
        .await
        .expect("insert items");

        // Add some relations for item3
        sqlx::query("INSERT INTO media_tags (media_id, tag_id) VALUES (?, 'tag1')")
            .bind(&item3.id)
            .execute(&db)
            .await
            .expect("insert tag");
        sqlx::query("INSERT INTO album_items (media_id, album_id) VALUES (?, 'album1')")
            .bind(&item3.id)
            .execute(&db)
            .await
            .expect("insert album");
        // ...and a journaled original from an earlier in-place edit.
        let originals = root.join("edit-originals");
        fs::create_dir_all(&originals).expect("create originals dir");
        let journaled = originals.join("deleted-original.jpg");
        fs::write(&journaled, b"original bytes").unwrap();
        sqlx::query(
            "INSERT INTO edit_backups (media_id, original_path, backup_path, size, sha256, created_at) VALUES (?, ?, ?, 14, NULL, 1)",
        )
        .bind(&item3.id)
        .bind(&deleted_path)
        .bind(journaled.to_string_lossy().into_owned())
        .execute(&db)
        .await
        .expect("insert edit backup");

        // An empty walk (an offline or emptied mount point) prunes nothing.
        let empty = HashSet::new();
        let removed = prune_missing_items(&db, root.to_str().unwrap(), &empty).await;
        assert_eq!(removed.expect("prune should succeed"), 0);
        // Prune with only file1 and file2 in seen_paths
        let mut seen = HashSet::new();
        seen.insert(file1.to_string_lossy().into_owned());
        seen.insert(file2.to_string_lossy().into_owned());

        let removed = prune_missing_items(&db, root.to_str().unwrap(), &seen)
            .await
            .expect("prune should succeed");
        assert_eq!(removed, 1, "should have removed the deleted file's row");
        assert!(
            !journaled.exists(),
            "the pruned item's journaled original is deleted, not orphaned"
        );

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media_items WHERE id = ?")
            .bind(&item3.id)
            .fetch_one(&db)
            .await
            .expect("count item3");
        assert_eq!(count, 0);

        let tag_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM media_tags WHERE media_id = ?")
                .bind(&item3.id)
                .fetch_one(&db)
                .await
                .expect("count tags");
        assert_eq!(tag_count, 0);
        let album_count: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM album_items WHERE media_id = ?")
                .bind(&item3.id)
                .fetch_one(&db)
                .await
                .expect("count albums");
        assert_eq!(album_count, 0);

        let remaining: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media_items")
            .fetch_one(&db)
            .await
            .expect("count remaining");
        assert_eq!(remaining, 2);

        fs::remove_dir_all(&root).ok();
    }

    /// Minimal schema for the move/import tests. Mirrors the columns the ingest
    /// and prune paths touch, including the foreign keys that prune and relink
    /// have to keep consistent.
    async fn move_test_db() -> sqlx::SqlitePool {
        let db = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open in-memory database");
        for statement in [
            "CREATE TABLE media_items (id TEXT PRIMARY KEY, path TEXT NOT NULL UNIQUE, name TEXT NOT NULL, title TEXT, extension TEXT NOT NULL, kind TEXT NOT NULL, size INTEGER NOT NULL, modified_at INTEGER NOT NULL, captured_at INTEGER, width INTEGER, height INTEGER, camera TEXT, lens TEXT, exposure TEXT, iso INTEGER, latitude REAL, longitude REAL, created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL, favorite INTEGER DEFAULT 0, hidden INTEGER DEFAULT 0, is_animated INTEGER NOT NULL DEFAULT 0, content_signature TEXT, sha256 TEXT, rating INTEGER, color_label TEXT)",
            "CREATE TABLE media_tags (media_id TEXT NOT NULL REFERENCES media_items (id) ON DELETE CASCADE, tag_id TEXT NOT NULL, PRIMARY KEY (media_id, tag_id))",
            "CREATE TABLE album_items (media_id TEXT NOT NULL REFERENCES media_items (id) ON DELETE CASCADE, album_id TEXT NOT NULL, PRIMARY KEY (media_id, album_id))",
            "CREATE TABLE edit_recipes (media_id TEXT PRIMARY KEY REFERENCES media_items (id) ON DELETE CASCADE, recipe TEXT, updated_at INTEGER)",
            "CREATE TABLE edit_backups (media_id TEXT PRIMARY KEY REFERENCES media_items (id) ON DELETE CASCADE, original_path TEXT NOT NULL, backup_path TEXT NOT NULL, size INTEGER NOT NULL, sha256 TEXT, created_at INTEGER NOT NULL)",
        ] {
            sqlx::query(statement)
                .execute(&db)
                .await
                .expect("create schema");
        }
        db
    }

    #[tokio::test]
    async fn a_moved_file_keeps_its_id_and_relations() {
        use super::{relink_moved_items, upsert_media_batch, MediaItem};
        use crate::models::stable_id;

        let db = move_test_db().await;
        let root = std::env::temp_dir().join(format!("visto-gallery-move-{}", Uuid::new_v4()));
        fs::create_dir_all(&root).expect("create test dir");

        let before = root.join("holiday.jpg");
        fs::write(&before, vec![3u8; 8192]).expect("write file");
        let mut item = MediaItem::new(
            before.to_string_lossy().into_owned(),
            "holiday.jpg".into(),
            "jpg".into(),
            "photo".into(),
            8192,
            1000,
        );
        item.content_signature = crate::media_signature::content_signature(&before);
        upsert_media_batch(&db, &[(item.clone(), None, None)])
            .await
            .expect("insert item");
        // User state is set by the toggle commands, not the ingest upsert.
        sqlx::query("UPDATE media_items SET favorite = 1 WHERE id = ?")
            .bind(&item.id)
            .execute(&db)
            .await
            .expect("favourite item");
        sqlx::query("INSERT INTO media_tags (media_id, tag_id) VALUES (?, 'tag-1')")
            .bind(&item.id)
            .execute(&db)
            .await
            .expect("insert tag");
        sqlx::query("INSERT INTO album_items (media_id, album_id) VALUES (?, 'album-1')")
            .bind(&item.id)
            .execute(&db)
            .await
            .expect("insert album");
        sqlx::query("INSERT INTO edit_recipes (media_id, recipe) VALUES (?, 'recipe')")
            .bind(&item.id)
            .execute(&db)
            .await
            .expect("insert recipe");

        // Rename inside the same source, as Finder does.
        let after = root.join("renamed-holiday.jpg");
        fs::rename(&before, &after).expect("move file");
        let after_path = after.to_string_lossy().into_owned();
        let mut seen = HashSet::new();
        seen.insert(after_path.clone());

        let relinked = relink_moved_items(&db, root.to_str().unwrap(), &seen)
            .await
            .expect("relink should succeed");
        assert_eq!(relinked, 1, "the rename should be followed");

        let new_id = stable_id(&after_path);
        let (id, path, favorite): (String, String, bool) =
            sqlx::query_as("SELECT id, path, favorite FROM media_items")
                .fetch_one(&db)
                .await
                .expect("read item");
        assert_eq!(id, new_id, "the id follows the new path");
        assert_eq!(path, after_path);
        assert!(favorite, "the favourite flag survives the move");

        for (table, column) in [("media_tags", "tag_id"), ("album_items", "album_id")] {
            let value: String = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                "SELECT {column} FROM {table} WHERE media_id = ?"
            )))
            .bind(&new_id)
            .fetch_one(&db)
            .await
            .unwrap_or_else(|_| panic!("relation in {table} should follow the move"));
            assert!(!value.is_empty());
        }
        let recipe_owner: String = sqlx::query_scalar("SELECT media_id FROM edit_recipes")
            .fetch_one(&db)
            .await
            .expect("recipe should follow the move");
        assert_eq!(recipe_owner, new_id);

        assert_eq!(
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM media_items")
                .fetch_one(&db)
                .await
                .expect("count items"),
            1,
            "a move must not leave a second row behind"
        );

        fs::remove_dir_all(&root).ok();
    }

    #[tokio::test]
    async fn a_relinked_row_survives_prune_from_the_same_snapshot() {
        use super::{
            catalog_rows_under_root, prune_missing_items_from, relink_moved_items_from,
            upsert_media_batch, MediaItem,
        };

        let db = move_test_db().await;
        let root = std::env::temp_dir().join(format!("visto-gallery-snapshot-{}", Uuid::new_v4()));
        fs::create_dir_all(&root).expect("create test dir");

        let before = root.join("beach.jpg");
        fs::write(&before, vec![7u8; 4096]).expect("write file");
        let mut item = MediaItem::new(
            before.to_string_lossy().into_owned(),
            "beach.jpg".into(),
            "jpg".into(),
            "photo".into(),
            4096,
            1000,
        );
        item.content_signature = crate::media_signature::content_signature(&before);
        upsert_media_batch(&db, &[(item, None, None)])
            .await
            .expect("insert item");

        let after = root.join("beach-renamed.jpg");
        fs::rename(&before, &after).expect("move file");
        let mut seen = HashSet::new();
        seen.insert(after.to_string_lossy().into_owned());

        // The scan loads the rows once, before the walk's results are applied.
        let catalog = catalog_rows_under_root(&db, root.to_str().unwrap())
            .await
            .expect("load snapshot");
        assert_eq!(catalog.len(), 1, "snapshot holds this root's rows");
        assert_eq!(
            catalog[0].path,
            before.to_string_lossy(),
            "the snapshot predates the move"
        );

        let relinked = relink_moved_items_from(&db, &catalog, root.to_str().unwrap(), &seen)
            .await
            .expect("relink should succeed");
        assert_eq!(relinked, 1);

        // Pruning from that stale snapshot must not delete the row it already
        // re-pointed: the row no longer exists under the old id.
        let pruned = prune_missing_items_from(&db, &catalog, root.to_str().unwrap(), &seen)
            .await
            .expect("prune should succeed");
        assert_eq!(pruned, 0, "the re-pointed row must survive the prune");
        assert_eq!(
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM media_items")
                .fetch_one(&db)
                .await
                .expect("count items"),
            1,
            "the moved file keeps exactly one row"
        );

        fs::remove_dir_all(&root).ok();
    }

    #[tokio::test]
    async fn the_catalog_snapshot_only_reads_the_scanned_root() {
        use super::{catalog_rows_under_root, upsert_media_batch, MediaItem};

        let db = move_test_db().await;
        let base = std::env::temp_dir().join(format!("visto-gallery-scope-{}", Uuid::new_v4()));
        let inside = base.join("inside");
        let elsewhere = base.join("elsewhere");
        fs::create_dir_all(&inside).expect("create inside");
        fs::create_dir_all(&elsewhere).expect("create elsewhere");

        let here = MediaItem::new(
            inside.join("here.jpg").to_string_lossy().into_owned(),
            "here.jpg".into(),
            "jpg".into(),
            "photo".into(),
            10,
            1000,
        );
        let away = MediaItem::new(
            elsewhere.join("away.jpg").to_string_lossy().into_owned(),
            "away.jpg".into(),
            "jpg".into(),
            "photo".into(),
            10,
            1000,
        );
        upsert_media_batch(&db, &[(here.clone(), None, None), (away, None, None)])
            .await
            .expect("insert items");

        let snapshot = catalog_rows_under_root(&db, inside.to_str().unwrap())
            .await
            .expect("load snapshot");
        assert_eq!(snapshot.len(), 1, "only the scanned root's rows are read");
        assert_eq!(snapshot[0].id, here.id);
        assert_eq!(snapshot[0].size, 10);

        fs::remove_dir_all(&base).ok();
    }

    #[tokio::test]
    async fn ambiguous_matches_are_left_to_the_import_path() {
        use super::{relink_moved_items, upsert_media_batch, MediaItem};

        let db = move_test_db().await;
        let root = std::env::temp_dir().join(format!("visto-gallery-ambig-{}", Uuid::new_v4()));
        fs::create_dir_all(&root).expect("create test dir");

        // Two vanished rows share one fingerprint, so nothing can tell which
        // one the new file used to be.
        let mut first = MediaItem::new(
            root.join("gone-a.jpg").to_string_lossy().into_owned(),
            "gone-a.jpg".into(),
            "jpg".into(),
            "photo".into(),
            512,
            1000,
        );
        first.content_signature = Some("same-content".into());
        let mut second = MediaItem::new(
            root.join("gone-b.jpg").to_string_lossy().into_owned(),
            "gone-b.jpg".into(),
            "jpg".into(),
            "photo".into(),
            512,
            1000,
        );
        second.content_signature = Some("same-content".into());
        upsert_media_batch(&db, &[(first, None, None), (second, None, None)])
            .await
            .expect("insert items");

        // A copy of that content appears under a new name.
        let copied = root.join("copy.jpg");
        fs::write(&copied, vec![0u8; 512]).expect("write copy");
        let mut seen = HashSet::new();
        seen.insert(copied.to_string_lossy().into_owned());

        let relinked = relink_moved_items(&db, root.to_str().unwrap(), &seen)
            .await
            .expect("relink should succeed");
        assert_eq!(relinked, 0, "an ambiguous fingerprint must not be guessed");
        assert_eq!(
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM media_items")
                .fetch_one(&db)
                .await
                .expect("count items"),
            2,
            "no row may be re-pointed"
        );

        fs::remove_dir_all(&root).ok();
    }

    #[tokio::test]
    async fn a_copy_beside_the_original_is_not_a_move() {
        use super::{relink_moved_items, upsert_media_batch, MediaItem};

        let db = move_test_db().await;
        let root = std::env::temp_dir().join(format!("visto-gallery-copy-{}", Uuid::new_v4()));
        fs::create_dir_all(&root).expect("create test dir");

        let original = root.join("original.jpg");
        fs::write(&original, vec![5u8; 4096]).expect("write file");
        let mut item = MediaItem::new(
            original.to_string_lossy().into_owned(),
            "original.jpg".into(),
            "jpg".into(),
            "photo".into(),
            4096,
            1000,
        );
        item.content_signature = crate::media_signature::content_signature(&original);
        upsert_media_batch(&db, &[(item.clone(), None, None)])
            .await
            .expect("insert item");

        let copy = root.join("duplicate.jpg");
        fs::copy(&original, &copy).expect("copy file");
        let mut seen = HashSet::new();
        seen.insert(item.path.clone());
        seen.insert(copy.to_string_lossy().into_owned());

        let relinked = relink_moved_items(&db, root.to_str().unwrap(), &seen)
            .await
            .expect("relink should succeed");
        assert_eq!(
            relinked, 0,
            "the original still exists, so the copy is a separate import"
        );

        fs::remove_dir_all(&root).ok();
    }
}

#[cfg(test)]
mod batch_export_tests {
    use super::*;
    use sqlx::sqlite::SqlitePoolOptions;

    fn temp_dir(label: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "visto-gallery-batch-test-{}-{}",
            label,
            Uuid::new_v4()
        ));
        std::fs::create_dir_all(&path).expect("create temp dir");
        path
    }

    async fn perf_db() -> SqlitePool {
        let db = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("open in-memory perf database");
        sqlx::query(
            "CREATE TABLE media_items (id TEXT PRIMARY KEY, path TEXT NOT NULL UNIQUE, name TEXT NOT NULL, title TEXT, extension TEXT NOT NULL, kind TEXT NOT NULL, size INTEGER NOT NULL, modified_at INTEGER NOT NULL, captured_at INTEGER, width INTEGER, height INTEGER, camera TEXT, lens TEXT, exposure TEXT, iso INTEGER, latitude REAL, longitude REAL, created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL, favorite INTEGER DEFAULT 0, hidden INTEGER DEFAULT 0, is_animated INTEGER NOT NULL DEFAULT 0, content_signature TEXT, sha256 TEXT, rating INTEGER, color_label TEXT)",
        )
        .execute(&db)
        .await
        .expect("create perf table");
        db
    }

    /// Manual microbenchmark of the real media inspection and SQLite write
    /// paths. Set VISTOGALLERY_PERF_ROOT to benchmark a real media folder; without
    /// it, the test creates a generated 10,000-image fixture. Run with:
    /// `cargo test scan_performance_benchmark -- --ignored --nocapture`
    #[tokio::test]
    #[ignore = "manual synthetic performance benchmark"]
    async fn scan_performance_benchmark() {
        const BATCH: usize = 100;
        let supplied_root = std::env::var_os("VISTOGALLERY_PERF_ROOT").map(PathBuf::from);
        let generated = supplied_root.is_none();
        let root = supplied_root.unwrap_or_else(|| temp_dir("scan-perf"));
        if generated {
            const FILES: usize = 10_000;
            let seed = root.join("seed.png");
            image::RgbaImage::from_pixel(8, 8, image::Rgba([80, 120, 160, 255]))
                .save(&seed)
                .expect("write seed image");
            for index in 0..FILES {
                std::fs::copy(&seed, root.join(format!("image-{index:05}.png")))
                    .expect("generate synthetic image");
            }
            std::fs::remove_file(seed).ok();
            // Exercise large-file size handling without allocating gigabytes
            // on disk or needing a codec-specific video sample.
            let large_video = root.join("large-video.mp4");
            std::fs::File::create(&large_video)
                .and_then(|file| file.set_len(2 * 1024 * 1024 * 1024))
                .expect("create sparse 2 GiB video fixture");
        }
        assert!(root.is_dir(), "performance fixture directory must exist");

        let paths: Vec<PathBuf> = walkdir::WalkDir::new(&root)
            .into_iter()
            .filter_map(|entry| entry.ok())
            .filter(|entry| entry.file_type().is_file())
            .filter(|entry| {
                let ext = entry
                    .path()
                    .extension()
                    .and_then(|value| value.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                is_media_file(&ext)
            })
            .map(|entry| entry.into_path())
            .collect();
        assert!(
            !paths.is_empty(),
            "fixture contains no supported media files"
        );
        let photo_count = paths
            .iter()
            .filter(|path| {
                let ext = path
                    .extension()
                    .and_then(|value| value.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                kind_for_ext(&ext) == "photo"
            })
            .count();
        let video_count = paths
            .iter()
            .filter(|path| {
                let ext = path
                    .extension()
                    .and_then(|value| value.to_str())
                    .unwrap_or("")
                    .to_lowercase();
                kind_for_ext(&ext) == "video"
            })
            .count();
        let now = now_ms();

        let legacy_db = perf_db().await;
        let legacy_start = std::time::Instant::now();
        for path in &paths {
            if let Some(row) = inspect_media_file(path, now) {
                upsert_media_batch(&legacy_db, std::slice::from_ref(&row))
                    .await
                    .expect("legacy per-file upsert");
            }
        }
        let legacy_elapsed = legacy_start.elapsed();

        let batch_db = perf_db().await;
        let batch_start = std::time::Instant::now();
        for chunk in paths.chunks(BATCH) {
            let rows: Vec<_> = chunk
                .iter()
                .filter_map(|path| inspect_media_file(path, now))
                .collect();
            upsert_media_batch(&batch_db, &rows)
                .await
                .expect("batched upsert");
        }
        let batch_elapsed = batch_start.elapsed();

        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media_items")
            .fetch_one(&batch_db)
            .await
            .expect("count imported media");
        assert_eq!(count, paths.len() as i64);
        if generated {
            let large_video_size: i64 = sqlx::query_scalar(
                "SELECT size FROM media_items WHERE path LIKE '%large-video.mp4'",
            )
            .fetch_one(&batch_db)
            .await
            .expect("read large video size");
            assert_eq!(large_video_size, 2 * 1024 * 1024 * 1024);
        }
        let label = if generated {
            "generated fixture"
        } else {
            "provided media folder"
        };
        #[cfg(debug_assertions)]
        println!(
            "Scan {label}: {} photos, {video_count} videos: per-file writes {:.2}s; batches of {BATCH}: {:.2}s; speedup {:.2}x",
            photo_count,
            legacy_elapsed.as_secs_f64(),
            batch_elapsed.as_secs_f64(),
            legacy_elapsed.as_secs_f64() / batch_elapsed.as_secs_f64()
        );

        legacy_db.close().await;
        batch_db.close().await;
        if generated {
            std::fs::remove_dir_all(root).ok();
        }
    }

    fn test_item(source: &Path) -> BatchExportItem {
        BatchExportItem {
            id: "item-1".to_string(),
            source_path: source.to_string_lossy().to_string(),
            index: 0,
            kind: Some(crate::media_kind::MediaKind::Photo),
            date: Some(1_710_000_000_000),
        }
    }

    fn test_request(
        items: Vec<BatchExportItem>,
        folder: &Path,
        format: &str,
    ) -> BatchExportRequest {
        BatchExportRequest {
            items,
            output_folder: folder.to_string_lossy().to_string(),
            pattern: "{name}_{number}".to_string(),
            format: format.to_string(),
            quality: 0.85,
            strip_metadata: true,
            max_dimension: Some(10),
        }
    }

    #[test]
    fn renders_tokens_and_replaces_extension() {
        let item = BatchExportItem {
            id: "1".to_string(),
            source_path: "/tmp/My Photo.JPG".to_string(),
            index: 4,
            kind: Some(crate::media_kind::MediaKind::Photo),
            date: Some(1_710_000_000_000),
        };

        assert_eq!(
            render_batch_filename(&item, "{name}_{number}", Some(1_710_000_000_000), "jpg"),
            "My Photo_005.jpg"
        );
        assert_eq!(
            render_batch_filename(&item, "{date}-{name}.png", Some(1_710_000_000_000), "jpg"),
            "2024-03-09-My Photo.jpg"
        );
        assert_eq!(
            render_batch_filename(&item, "original.jpg", None, "webp"),
            "original.webp"
        );
    }

    #[test]
    fn exports_a_resized_jpeg() {
        let folder = temp_dir("resize");
        let source = folder.join("photo.png");
        image::RgbaImage::from_pixel(20, 10, image::Rgba([120, 30, 40, 255]))
            .save(&source)
            .expect("write source image");

        let item = test_item(&source);
        let request = test_request(vec![item.clone()], &folder, "jpeg");
        let mut used = HashSet::new();
        let output = export_batch_item(&item, &request, &folder, 85, &mut used)
            .expect("export should succeed");

        assert!(output.exists(), "output file should exist");
        assert_eq!(output.file_name().unwrap(), "photo_001.jpg");
        assert_eq!(image::image_dimensions(&output).unwrap(), (10, 5));

        std::fs::remove_dir_all(&folder).ok();
    }

    #[test]
    fn avoids_overwriting_existing_files() {
        let folder = temp_dir("collision");
        let source = folder.join("photo.png");
        image::RgbaImage::from_pixel(8, 8, image::Rgba([20, 40, 60, 255]))
            .save(&source)
            .expect("write source image");

        let item = test_item(&source);
        let request = test_request(vec![item.clone()], &folder, "png");
        let first = export_batch_item(&item, &request, &folder, 85, &mut HashSet::new())
            .expect("first export");
        let second = export_batch_item(&item, &request, &folder, 85, &mut HashSet::new())
            .expect("second export");

        assert_eq!(first.file_name().unwrap(), "photo_001.png");
        assert_eq!(second.file_name().unwrap(), "photo_001-2.png");
        assert!(first.exists() && second.exists());

        std::fs::remove_dir_all(&folder).ok();
    }

    #[test]
    fn cancel_stops_an_export_between_items_and_only_for_that_run() {
        let folder = temp_dir("cancel");
        let mut items = Vec::new();
        for (index, name) in ["a", "b", "c"].iter().enumerate() {
            let source = folder.join(format!("{name}.png"));
            image::RgbaImage::from_pixel(20, 10, image::Rgba([90, 30, 40, 255]))
                .save(&source)
                .expect("write source image");
            items.push(BatchExportItem {
                id: format!("item-{index}"),
                source_path: source.to_string_lossy().to_string(),
                index: index as u32,
                kind: Some(crate::media_kind::MediaKind::Photo),
                date: Some(1_710_000_000_000),
            });
        }
        let request = test_request(items, &folder, "jpeg");

        // Cancel arrives while the first item is being reported.
        let cancelled_flag = std::sync::atomic::AtomicBool::new(false);
        let mut seen = Vec::new();
        let (outputs, failed, cancelled) = run_batch_export(
            &request.items,
            &request,
            &folder,
            85,
            &cancelled_flag,
            |processed, label| {
                seen.push((processed, label.to_string()));
                if processed == 1 {
                    cancelled_flag.store(true, std::sync::atomic::Ordering::SeqCst);
                }
            },
        );

        assert!(cancelled, "the run must report that it stopped early");
        assert_eq!(seen, vec![(1, "a.png".to_string())]);
        assert_eq!(outputs.len(), 1, "items after the cancel are not exported");
        assert!(failed.is_empty());
        assert!(folder.join("a_001.jpg").exists());
        assert!(
            !folder.join("b_002.jpg").exists(),
            "the cancelled run must not write the second item"
        );

        // A second export owns its own flag and is unaffected by the cancel.
        let fresh_flag = std::sync::atomic::AtomicBool::new(false);
        let (outputs, failed, cancelled) = run_batch_export(
            &request.items,
            &request,
            &folder,
            85,
            &fresh_flag,
            |_, _| {},
        );

        assert!(!cancelled);
        assert!(failed.is_empty());
        assert_eq!(outputs.len(), 3, "every item is exported");

        std::fs::remove_dir_all(&folder).ok();
    }

    #[test]
    fn copies_untouched_source_format() {
        let folder = temp_dir("copy");
        let source = folder.join("clip.mp4");
        std::fs::write(&source, b"not a real video, but a real file").expect("write source");

        let mut item = test_item(&source);
        item.kind = Some(crate::media_kind::MediaKind::Video);
        let mut request = test_request(vec![item.clone()], &folder, "source");
        request.max_dimension = None;
        request.strip_metadata = false;

        let mut used = HashSet::new();
        let output = export_batch_item(&item, &request, &folder, 85, &mut used)
            .expect("video should copy unchanged");

        assert_eq!(
            std::fs::read(&output).unwrap(),
            std::fs::read(&source).unwrap()
        );
        std::fs::remove_dir_all(&folder).ok();
    }

    fn folder_listing(folder: &Path, ignore: &str) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(folder)
            .unwrap()
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .filter(|name| name != ignore)
            .collect();
        names.sort();
        names
    }

    #[test]
    fn failed_export_leaves_neither_output_nor_temp() {
        let folder = temp_dir("failed-export");
        let source = folder.join("broken.png");
        // Not an image at all: both the decoder and the `sips` fallback fail.
        std::fs::write(&source, b"definitely not a png").expect("write source");

        let item = test_item(&source);
        let request = test_request(vec![item.clone()], &folder, "jpeg");

        export_batch_item(&item, &request, &folder, 85, &mut HashSet::new())
            .expect_err("a corrupt source must not export");

        assert_eq!(
            folder_listing(&folder, "broken.png"),
            Vec::<String>::new(),
            "no partial file or temp may survive a failed encode"
        );
        std::fs::remove_dir_all(&folder).ok();
    }

    #[test]
    fn zero_byte_export_is_reclaimed_but_finished_files_are_not() {
        let folder = temp_dir("zero-byte");
        let destination = folder.join("photo_001.png");
        std::fs::write(&destination, b"").expect("write empty placeholder");

        let mut used = HashSet::new();
        let path =
            crate::commands::batch_pipeline::unique_batch_path(&folder, "photo_001.png", &mut used);
        assert_eq!(path.file_name().unwrap(), "photo_001.png");

        std::fs::write(&destination, b"finished").expect("write finished export");
        let mut used = HashSet::new();
        let path =
            crate::commands::batch_pipeline::unique_batch_path(&folder, "photo_001.png", &mut used);
        assert_eq!(path.file_name().unwrap(), "photo_001-2.png");

        std::fs::remove_dir_all(&folder).ok();
    }

    #[test]
    fn catalog_paths_replace_renderer_paths() {
        let trusted = BatchExportItem {
            id: "kept".to_string(),
            source_path: "/etc/passwd".to_string(),
            index: 0,
            kind: Some(crate::media_kind::MediaKind::Photo),
            date: None,
        };
        let stale = BatchExportItem {
            id: "gone".to_string(),
            source_path: "/tmp/elsewhere.jpg".to_string(),
            index: 1,
            kind: Some(crate::media_kind::MediaKind::Photo),
            date: None,
        };

        let mut catalog_paths = std::collections::HashMap::new();
        catalog_paths.insert(
            "kept".to_string(),
            "/Users/me/Pictures/photo.jpg".to_string(),
        );

        let (kept, rejected) = resolve_batch_items(vec![trusted, stale], &catalog_paths);

        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].source_path, "/Users/me/Pictures/photo.jpg");
        assert_eq!(rejected.len(), 1);
        assert_eq!(rejected[0].item_id, "gone");
        assert_eq!(rejected[0].code, ErrorCode::NotFound);
    }
}

/// The folder the user picked in the native dialog for this run. Recorded
/// server-side so `batch_export` can accept the renderer's claimed destination
/// only when the user actually chose it. Process-global is fine: this app has
/// one window and one batch destination at a time.
static EXPORT_FOLDER_GRANT: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

#[tauri::command]
pub async fn choose_export_folder(app: tauri::AppHandle) -> Result<String, CommandError> {
    let picked = app
        .dialog()
        .file()
        .set_title("Choose an export folder")
        .blocking_pick_folder()
        .ok_or_else(|| CommandError::new(ErrorCode::Cancelled, "Export cancelled by user"))?;
    let path = picked
        .into_path()
        .map_err(|e| CommandError::new(ErrorCode::Dialog, e.to_string()))?;
    let canonical = path.canonicalize().unwrap_or(path);

    *EXPORT_FOLDER_GRANT
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(canonical.clone());

    Ok(canonical.to_string_lossy().into_owned())
}

/// The granted folder, when `claimed` resolves to exactly that directory.
fn granted_export_folder(claimed: &str) -> Option<PathBuf> {
    let claimed = Path::new(claimed.trim()).canonicalize().ok()?;
    let granted = EXPORT_FOLDER_GRANT
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone()?;
    (granted == claimed).then_some(granted)
}

/// Ask the user where to put the exports. The folder the renderer sent is only
/// used as the dialog's starting point: the destination that is actually
/// written to always comes from the native dialog.
fn pick_export_folder(app: &tauri::AppHandle, suggested: &str) -> Result<PathBuf, CommandError> {
    let mut dialog = app.dialog().file().set_title("Choose an export folder");
    let suggested = suggested.trim();
    if !suggested.is_empty() && Path::new(suggested).is_dir() {
        dialog = dialog.set_directory(suggested);
    }
    let picked = dialog
        .blocking_pick_folder()
        .ok_or_else(|| CommandError::new(ErrorCode::Cancelled, "Export cancelled by user"))?;
    picked
        .into_path()
        .map_err(|e| CommandError::new(ErrorCode::Dialog, e.to_string()))
}

/// Keep only the items the catalog still knows about, replacing the renderer's
/// `source_path` with the catalog's canonical path.
fn resolve_batch_items(
    items: Vec<BatchExportItem>,
    catalog_paths: &std::collections::HashMap<String, String>,
) -> (Vec<BatchExportItem>, Vec<BatchExportError>) {
    let mut kept = Vec::with_capacity(items.len());
    let mut rejected = Vec::new();
    for mut item in items {
        match catalog_paths.get(&item.id) {
            Some(path) => {
                item.source_path = path.clone();
                kept.push(item);
            }
            None => rejected.push(BatchExportError {
                item_id: item.id.clone(),
                code: ErrorCode::NotFound,
                error: "This item is no longer in the library.".to_string(),
            }),
        }
    }
    (kept, rejected)
}

/// Run the export loop with the caller's cancel flag and progress sink.
///
/// Kept out of the command body so a test can prove that Cancel stops a run
/// between items without needing a Tauri app handle.
fn run_batch_export(
    items: &[BatchExportItem],
    request: &BatchExportRequest,
    folder: &Path,
    quality: u8,
    cancel: &std::sync::atomic::AtomicBool,
    mut progress: impl FnMut(usize, &str),
) -> (Vec<String>, Vec<BatchExportError>, bool) {
    let mut outputs: Vec<String> = Vec::new();
    let mut failed: Vec<BatchExportError> = Vec::new();
    let mut used_names: HashSet<String> = HashSet::new();

    for (position, item) in items.iter().enumerate() {
        if cancel.load(Ordering::SeqCst) {
            return (outputs, failed, true);
        }

        let label = Path::new(&item.source_path)
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or(&item.source_path)
            .to_string();

        match export_batch_item(item, request, folder, quality, &mut used_names) {
            Ok(path) => outputs.push(path.to_string_lossy().to_string()),
            Err(error) => failed.push(BatchExportError {
                item_id: item.id.clone(),
                code: error.code,
                error: error.message,
            }),
        }

        progress(position + 1, &label);
    }

    (outputs, failed, false)
}

#[tauri::command]
pub async fn batch_export(
    app: tauri::AppHandle,
    mut request: BatchExportRequest,
    catalog: State<'_, crate::Catalog>,
    state: State<'_, crate::AppState>,
) -> Result<BatchExportResult, CommandError> {
    // This run's own flag: a new export cannot clear another export's Cancel.
    let cancel = state.batch_cancel.start();
    let cancel_flag = cancel.flag();

    if request.items.is_empty() {
        return Err(CommandError::invalid(
            "Select at least one item to export.".to_string(),
        ));
    }

    // The destination must be the folder the user picked in the native dialog.
    // If the renderer's claim does not match that grant, ask again rather than
    // write anywhere it names.
    let folder = match granted_export_folder(&request.output_folder) {
        Some(folder) => folder,
        None => pick_export_folder(&app, &request.output_folder)?,
    };

    // Resolve every source from the catalog. The renderer's `source_path` is
    // never trusted, so a crafted request cannot read a file outside the
    // library (or one the user has not selected in this app).
    let db = super::get_db(&catalog)?;
    let ids: Vec<String> = request.items.iter().map(|item| item.id.clone()).collect();
    let mut query = sqlx::QueryBuilder::new("SELECT id, path FROM media_items WHERE id IN (");
    {
        let mut separated = query.separated(", ");
        for id in &ids {
            separated.push_bind(id);
        }
    }
    query.push(")");
    let rows = query.build().fetch_all(&db).await?;
    let catalog_paths: std::collections::HashMap<String, String> = rows
        .into_iter()
        .map(|row| (row.get("id"), row.get("path")))
        .collect();

    let (items, mut failed) =
        resolve_batch_items(std::mem::take(&mut request.items), &catalog_paths);
    request.items = items;

    let total = request.items.len() as u32;
    if total == 0 {
        return Ok(BatchExportResult {
            exported: 0,
            failed,
            outputs: Vec::new(),
            cancelled: false,
        });
    }

    // Decoding and encoding are CPU/disk bound; keep them off the async runtime.
    tauri::async_runtime::spawn_blocking(move || {
        let quality = (request.quality * 100.0).round().clamp(1.0, 100.0) as u8;
        let (outputs, export_failed, cancelled) = run_batch_export(
            &request.items,
            &request,
            &folder,
            quality,
            &cancel_flag,
            |processed, label| {
                let _ = app.emit(
                    "batch-progress",
                    BatchExportProgress {
                        current: processed as u32,
                        total,
                        current_file: label.to_string(),
                    },
                );
            },
        );
        failed.extend(export_failed);

        let processed = (outputs.len() + failed.len()) as u32;
        let _ = app.emit(
            "batch-progress",
            BatchExportProgress {
                current: processed,
                total,
                current_file: String::new(),
            },
        );

        Ok(BatchExportResult {
            exported: outputs.len() as u32,
            failed,
            outputs,
            cancelled,
        })
    })
    .await
    .map_err(|e| CommandError::internal(format!("Batch export stopped unexpectedly: {}", e)))?
}

use super::*;
use sqlx::sqlite::SqlitePoolOptions;

async fn test_db() -> SqlitePool {
    let db = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("open in-memory database");

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS media_items (id TEXT PRIMARY KEY, path TEXT NOT NULL UNIQUE, name TEXT NOT NULL, extension TEXT NOT NULL, kind TEXT NOT NULL, size INTEGER NOT NULL, modified_at INTEGER NOT NULL, created_at INTEGER NOT NULL, updated_at INTEGER NOT NULL)",
    )
    .execute(&db)
    .await
    .expect("create media_items");

    sqlx::query(
        r#"
        CREATE TABLE IF NOT EXISTS edit_recipes (
            media_id TEXT PRIMARY KEY REFERENCES media_items (id) ON DELETE CASCADE,
            edits TEXT NOT NULL,
            crop TEXT,
            history TEXT NOT NULL,
            history_index INTEGER NOT NULL DEFAULT 0,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS edit_presets (
            id TEXT PRIMARY KEY,
            name TEXT NOT NULL,
            edits TEXT NOT NULL,
            crop TEXT,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL
        );
        CREATE TABLE IF NOT EXISTS edit_backups (
            media_id TEXT PRIMARY KEY,
            original_path TEXT NOT NULL,
            backup_path TEXT NOT NULL,
            size INTEGER NOT NULL,
            sha256 TEXT,
            created_at INTEGER NOT NULL
        );
        "#,
    )
    .execute(&db)
    .await
    .expect("create edit tables");

    db
}

/// `EditRecipe`/`EditPreset` store opaque JSON but advertise `EditValues`
/// and `CropState` to TypeScript. Keep those overrides honest: the shapes
/// the editor sends must deserialize into the Rust types.
#[test]
fn ts_override_shapes_deserialize() {
    let edits: EditValues = serde_json::from_value(serde_json::json!({
        "exposure": 25,
        "contrast": -10,
        "warmth": 0,
        "shadows": 0,
        "highlights": 0,
        "saturation": 0,
        "rotation": 90,
        "flip": false
    }))
    .expect("EditValues shape");
    assert_eq!(edits.rotation, 90);
    assert!(!edits.flip);

    let numeric: CropState = serde_json::from_value(serde_json::json!({
        "enabled": true,
        "x": 0.1,
        "y": 0.1,
        "width": 0.8,
        "height": 0.8,
        "aspectRatio": 1.5
    }))
    .expect("CropState with a numeric ratio");
    assert_eq!(numeric.aspect_ratio, serde_json::json!(1.5));

    let free: CropState = serde_json::from_value(serde_json::json!({
        "enabled": true,
        "x": 0.0,
        "y": 0.0,
        "width": 1.0,
        "height": 1.0,
        "aspectRatio": "free"
    }))
    .expect("CropState with a free ratio");
    assert_eq!(free.aspect_ratio, serde_json::json!("free"));
}

#[tokio::test]
async fn test_save_and_get_edit_recipe() {
    let db = test_db().await;

    // Insert dummy media item
    sqlx::query("INSERT INTO media_items (id, path, name, extension, kind, size, modified_at, created_at, updated_at) VALUES ('item-1', '/tmp/1.jpg', '1.jpg', 'jpg', 'photo', 100, 1, 1, 1)")
        .execute(&db)
        .await
        .expect("insert media item");

    let edits = serde_json::json!({
        "exposure": 25,
        "contrast": -10,
        "rotation": 90,
        "flip": false
    });
    let history = serde_json::json!([edits]);

    let edits_json = serde_json::to_string(&edits).unwrap();
    let history_json = serde_json::to_string(&history).unwrap();
    let now = 1000i64;

    sqlx::query(
        r#"
        INSERT INTO edit_recipes (media_id, edits, crop, history, history_index, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        "#,
    )
    .bind("item-1")
    .bind(&edits_json)
    .bind(None::<String>)
    .bind(&history_json)
    .bind(0i32)
    .bind(now)
    .bind(now)
    .execute(&db)
    .await
    .expect("insert recipe");

    let fetched = get_edit_recipe_inner(&db, "item-1").await;
    assert!(
        fetched.is_ok(),
        "get_edit_recipe_inner failed: {:?}",
        fetched.err()
    );
    let recipe = fetched.unwrap().expect("recipe should exist");
    assert_eq!(recipe.media_id, "item-1");
    assert_eq!(recipe.edits["exposure"], 25);
}

#[tokio::test]
async fn test_upsert_and_delete_recipe() {
    let db = test_db().await;

    sqlx::query("INSERT INTO media_items (id, path, name, extension, kind, size, modified_at, created_at, updated_at) VALUES ('item-2', '/tmp/2.jpg', '2.jpg', 'jpg', 'photo', 100, 1, 1, 1)")
        .execute(&db)
        .await
        .expect("insert media item");

    let edits1 = serde_json::json!({ "exposure": 10 });
    let edits2 = serde_json::json!({ "exposure": 50, "warmth": 20 });
    let crop =
        serde_json::json!({ "enabled": true, "x": 0.1, "y": 0.1, "width": 0.8, "height": 0.8 });

    // Save v1
    let edits1_json = serde_json::to_string(&edits1).unwrap();
    let history1_json = serde_json::to_string(&serde_json::json!([edits1])).unwrap();
    sqlx::query(
        r#"
        INSERT INTO edit_recipes (media_id, edits, crop, history, history_index, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        ON CONFLICT(media_id) DO UPDATE SET
            edits = excluded.edits, crop = excluded.crop, history = excluded.history,
            history_index = excluded.history_index, updated_at = excluded.updated_at
        "#,
    )
    .bind("item-2")
    .bind(&edits1_json)
    .bind(None::<String>)
    .bind(&history1_json)
    .bind(0i32)
    .bind(100i64)
    .bind(100i64)
    .execute(&db)
    .await
    .unwrap();

    // Update to v2
    let edits2_json = serde_json::to_string(&edits2).unwrap();
    let crop_json = serde_json::to_string(&crop).unwrap();
    let history2_json = serde_json::to_string(&serde_json::json!([edits1, edits2])).unwrap();
    sqlx::query(
        r#"
        INSERT INTO edit_recipes (media_id, edits, crop, history, history_index, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        ON CONFLICT(media_id) DO UPDATE SET
            edits = excluded.edits, crop = excluded.crop, history = excluded.history,
            history_index = excluded.history_index, updated_at = excluded.updated_at
        "#,
    )
    .bind("item-2")
    .bind(&edits2_json)
    .bind(Some(&crop_json))
    .bind(&history2_json)
    .bind(1i32)
    .bind(100i64)
    .bind(200i64)
    .execute(&db)
    .await
    .unwrap();

    let updated = get_edit_recipe_inner(&db, "item-2").await.unwrap().unwrap();
    assert_eq!(updated.edits["exposure"], 50);
    assert_eq!(updated.edits["warmth"], 20);
    assert_eq!(updated.history_index, 1);
    assert!(updated.crop.is_some());

    // Delete
    sqlx::query("DELETE FROM edit_recipes WHERE media_id = ?")
        .bind("item-2")
        .execute(&db)
        .await
        .unwrap();

    let after_delete = get_edit_recipe_inner(&db, "item-2").await.unwrap();
    assert!(after_delete.is_none());
}

#[tokio::test]
async fn test_copy_recipe_and_presets() {
    let db = test_db().await;

    sqlx::query("INSERT INTO media_items (id, path, name, extension, kind, size, modified_at, created_at, updated_at) VALUES ('src-1', '/tmp/s.jpg', 's.jpg', 'jpg', 'photo', 100, 1, 1, 1), ('dst-1', '/tmp/d.jpg', 'd.jpg', 'jpg', 'photo', 100, 1, 1, 1)")
        .execute(&db)
        .await
        .expect("insert items");

    let edits = serde_json::json!({ "saturation": 30, "contrast": 15 });
    let edits_json = serde_json::to_string(&edits).unwrap();
    let history_json = serde_json::to_string(&serde_json::json!([edits])).unwrap();

    sqlx::query(
        "INSERT INTO edit_recipes (media_id, edits, crop, history, history_index, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind("src-1")
    .bind(&edits_json)
    .bind(None::<String>)
    .bind(&history_json)
    .bind(0i32)
    .bind(100i64)
    .bind(100i64)
    .execute(&db)
    .await
    .unwrap();

    // Copy from src-1 to dst-1
    let src = get_edit_recipe_inner(&db, "src-1").await.unwrap().unwrap();
    sqlx::query(
        r#"
        INSERT INTO edit_recipes (media_id, edits, crop, history, history_index, created_at, updated_at)
        VALUES (?, ?, ?, ?, ?, ?, ?)
        ON CONFLICT(media_id) DO UPDATE SET
            edits = excluded.edits, crop = excluded.crop, history = excluded.history,
            history_index = excluded.history_index, updated_at = excluded.updated_at
        "#,
    )
    .bind("dst-1")
    .bind(serde_json::to_string(&src.edits).unwrap())
    .bind(None::<String>)
    .bind(serde_json::to_string(&src.history).unwrap())
    .bind(src.history_index)
    .bind(200i64)
    .bind(200i64)
    .execute(&db)
    .await
    .unwrap();

    let dst = get_edit_recipe_inner(&db, "dst-1").await.unwrap().unwrap();
    assert_eq!(dst.media_id, "dst-1");
    assert_eq!(dst.edits["saturation"], 30);
    assert_eq!(dst.edits["contrast"], 15);
}

fn temp_dir(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("visto-revert-{label}-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).expect("create temp dir");
    dir
}

async fn insert_media(db: &SqlitePool, id: &str, path: &Path) {
    sqlx::query(
        "INSERT INTO media_items (id, path, name, extension, kind, size, modified_at, created_at, updated_at) VALUES (?, ?, 'photo.jpg', 'jpg', 'photo', 1, 1, 1, 1)",
    )
    .bind(id)
    .bind(path.to_string_lossy().into_owned())
    .execute(db)
    .await
    .expect("insert media item");
}

async fn insert_journal(db: &SqlitePool, id: &str, source: &Path, backup: &Path) {
    let size = std::fs::metadata(backup).expect("backup metadata").len() as i64;
    let hash = super::compute_sha256(backup);
    sqlx::query(
        "INSERT INTO edit_backups (media_id, original_path, backup_path, size, sha256, created_at) VALUES (?, ?, ?, ?, ?, 1)",
    )
    .bind(id)
    .bind(source.to_string_lossy().into_owned())
    .bind(backup.to_string_lossy().into_owned())
    .bind(size)
    .bind(hash)
    .execute(db)
    .await
    .expect("insert journal");
}

#[tokio::test]
async fn test_revert_restores_journaled_original_and_cleans_up() {
    let db = test_db().await;
    let dir = temp_dir("journal");
    let source = dir.join("photo.jpg");
    let backup = dir.join("originals").join("item-1.jpg");
    std::fs::create_dir_all(backup.parent().unwrap()).unwrap();
    std::fs::write(&source, b"edited-bytes").unwrap();
    std::fs::write(&backup, b"original-bytes").unwrap();

    insert_media(&db, "item-1", &source).await;
    insert_journal(&db, "item-1", &source, &backup).await;
    sqlx::query(
        "INSERT INTO edit_recipes (media_id, edits, crop, history, history_index, created_at, updated_at) VALUES ('item-1', '{}', NULL, '[]', 0, 1, 1)",
    )
    .execute(&db)
    .await
    .unwrap();

    assert!(revert_edit_recipe_inner(&db, "item-1").await.unwrap());
    assert_eq!(std::fs::read(&source).unwrap(), b"original-bytes");
    assert!(!backup.exists());
    let leftovers: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains(".tmp-"))
        .collect();
    assert!(
        leftovers.is_empty(),
        "the atomic restore must not leave temp files behind: {leftovers:?}"
    );
    let journals: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM edit_backups WHERE media_id = 'item-1'")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(journals, 0);
    let recipes: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM edit_recipes WHERE media_id = 'item-1'")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(recipes, 0);
}

#[tokio::test]
async fn test_revert_refuses_a_wrong_size_backup() {
    let db = test_db().await;
    let dir = temp_dir("wrong-size");
    let source = dir.join("photo.jpg");
    let backup = dir.join("originals").join("item-2.jpg");
    std::fs::create_dir_all(backup.parent().unwrap()).unwrap();
    std::fs::write(&source, b"edited-bytes").unwrap();
    std::fs::write(&backup, b"original-bytes").unwrap();

    insert_media(&db, "item-2", &source).await;
    sqlx::query(
        "INSERT INTO edit_backups (media_id, original_path, backup_path, size, sha256, created_at) VALUES ('item-2', ?, ?, 999, NULL, 1)",
    )
    .bind(source.to_string_lossy().into_owned())
    .bind(backup.to_string_lossy().into_owned())
    .execute(&db)
    .await
    .unwrap();

    let error = revert_edit_recipe_inner(&db, "item-2")
        .await
        .expect_err("wrong-size backup should be refused");
    assert!(error.message.contains("incomplete"));
    assert_eq!(std::fs::read(&source).unwrap(), b"edited-bytes");
}

#[tokio::test]
async fn test_revert_refuses_a_wrong_hash_backup() {
    let db = test_db().await;
    let dir = temp_dir("wrong-hash");
    let source = dir.join("photo.jpg");
    let backup = dir.join("originals").join("item-3.jpg");
    std::fs::create_dir_all(backup.parent().unwrap()).unwrap();
    std::fs::write(&source, b"edited-bytes").unwrap();
    std::fs::write(&backup, b"original-bytes").unwrap();

    insert_media(&db, "item-3", &source).await;
    sqlx::query(
        "INSERT INTO edit_backups (media_id, original_path, backup_path, size, sha256, created_at) VALUES ('item-3', ?, ?, ?, 'deadbeef', 1)",
    )
    .bind(source.to_string_lossy().into_owned())
    .bind(backup.to_string_lossy().into_owned())
    .bind(14i64)
    .execute(&db)
    .await
    .unwrap();

    let error = revert_edit_recipe_inner(&db, "item-3")
        .await
        .expect_err("wrong-hash backup should be refused");
    assert!(error.message.contains("fingerprint"));
    assert_eq!(std::fs::read(&source).unwrap(), b"edited-bytes");
}

#[tokio::test]
async fn test_revert_uses_legacy_bak_when_no_journal_exists() {
    let db = test_db().await;
    let dir = temp_dir("legacy");
    let source = dir.join("photo.jpg");
    let backup = dir.join("photo.bak");
    std::fs::write(&source, b"edited-bytes").unwrap();
    std::fs::write(&backup, b"original-bytes").unwrap();

    insert_media(&db, "item-4", &source).await;

    assert!(revert_edit_recipe_inner(&db, "item-4").await.unwrap());
    assert_eq!(std::fs::read(&source).unwrap(), b"original-bytes");
    assert!(!backup.exists());
}

#[tokio::test]
async fn revert_waits_for_an_in_place_edit_in_progress() {
    let db = test_db().await;
    let dir = temp_dir("revert-waits");
    let source = dir.join("photo.jpg");
    std::fs::write(&source, b"original-bytes").unwrap();
    insert_media(&db, "item-lock", &source).await;

    let edit = crate::commands::media::IN_PLACE_EDIT_LOCK.lock().await;
    let revert = tokio::spawn({
        let db = db.clone();
        async move { revert_edit_recipe_inner(&db, "item-lock").await }
    });
    tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    assert!(
        !revert.is_finished(),
        "revert must not run while an edit holds the file"
    );
    drop(edit);
    assert!(!revert.await.unwrap().unwrap());
}

#[tokio::test]
async fn test_revert_with_no_backup_returns_false_and_clears_recipe() {
    let db = test_db().await;
    let dir = temp_dir("no-backup");
    let source = dir.join("photo.jpg");
    std::fs::write(&source, b"original-bytes").unwrap();

    insert_media(&db, "item-5", &source).await;
    sqlx::query(
        "INSERT INTO edit_recipes (media_id, edits, crop, history, history_index, created_at, updated_at) VALUES ('item-5', '{}', NULL, '[]', 0, 1, 1)",
    )
    .execute(&db)
    .await
    .unwrap();

    assert!(!revert_edit_recipe_inner(&db, "item-5").await.unwrap());
    assert_eq!(std::fs::read(&source).unwrap(), b"original-bytes");
    let recipes: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM edit_recipes WHERE media_id = 'item-5'")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(recipes, 0);
}

#[tokio::test]
async fn test_failed_revert_keeps_the_edited_file_and_the_journal() {
    let db = test_db().await;
    let dir = temp_dir("restore-fails");
    // The catalog says this path is a file, but a directory now sits
    // there, so the final rename cannot replace it.
    let source = dir.join("photo.jpg");
    std::fs::create_dir(&source).expect("create blocking directory");
    let backup = dir.join("originals").join("item-6.jpg");
    std::fs::create_dir_all(backup.parent().unwrap()).unwrap();
    std::fs::write(&backup, b"original-bytes").unwrap();

    insert_media(&db, "item-6", &source).await;
    insert_journal(&db, "item-6", &source, &backup).await;

    let error = revert_edit_recipe_inner(&db, "item-6")
        .await
        .expect_err("a restore that cannot replace the target must fail");
    assert!(
        error.message.contains("Could not finish writing"),
        "unexpected error: {}",
        error.message
    );

    assert!(backup.exists(), "the journaled original must be kept");
    let journals: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM edit_backups WHERE media_id = 'item-6'")
            .fetch_one(&db)
            .await
            .unwrap();
    assert_eq!(journals, 1, "the journal must survive a failed restore");
    let leftovers: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|name| name.contains(".tmp-"))
        .collect();
    assert!(
        leftovers.is_empty(),
        "a failed restore must not leave temp files behind: {leftovers:?}"
    );

    std::fs::remove_dir_all(&dir).ok();
}

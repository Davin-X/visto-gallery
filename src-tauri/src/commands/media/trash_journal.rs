//! Keeps a trashed item's catalog rows so Undo can put them back.

use crate::commands::TrashHistoryItem;
use crate::errors::CommandError;

/// Tables that hold an item's catalog state, with the column that names it.
/// `media_items` comes first so a restore recreates the item before its rows.
const JOURNALED_TABLES: [(&str, &str); 6] = [
    ("media_items", "id"),
    ("album_items", "media_id"),
    ("media_tags", "media_id"),
    ("edit_recipes", "media_id"),
    ("edit_versions", "media_id"),
    ("edit_backups", "media_id"),
];

/// How long a trashed item's catalog state (and its saved edit original) is
/// kept for Undo.
const TRASH_JOURNAL_DAYS: i64 = 30;

/// Journaled edit originals that no live catalog row still points at.
const UNUSED_ORIGINALS: &str = "SELECT json_extract(row_json, '$.backup_path') FROM trash_journal
     WHERE tbl = 'edit_backups'
     AND json_extract(row_json, '$.backup_path') NOT IN (SELECT backup_path FROM edit_backups)";

/// Column names of `table` as the schema has them now; empty if it does not exist.
async fn table_columns(
    conn: &mut sqlx::SqliteConnection,
    table: &str,
) -> Result<Vec<String>, sqlx::Error> {
    sqlx::query_scalar("SELECT name FROM pragma_table_info(?)")
        .bind(table)
        .fetch_all(conn)
        .await
}

/// Delete the catalog rows for `trashed` ids in one transaction. Their rows are
/// first copied into `trash_journal` so Undo can restore albums, tags, ratings
/// and edit history, and their edit originals stay on disk. Returns the edit
/// originals of journal entries that just expired, for the caller to delete.
pub(crate) async fn remove_trashed_rows(
    db: &sqlx::SqlitePool,
    trashed: &[String],
) -> Result<Vec<String>, CommandError> {
    let catalog_error =
        |e: sqlx::Error| CommandError::database(format!("could not update the catalog: {}", e));
    let mut transaction = db.begin().await.map_err(catalog_error)?;

    let cutoff = format!("-{TRASH_JOURNAL_DAYS} days");
    // Ids come from the path, so a re-imported file can own the same original again.
    let mut expired: Vec<String> = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "{UNUSED_ORIGINALS} AND trashed_at < CAST(strftime('%s', 'now', ?) AS INTEGER)"
    )))
    .bind(&cutoff)
    .fetch_all(&mut *transaction)
    .await
    .map_err(catalog_error)?;
    sqlx::query(
        "DELETE FROM trash_journal WHERE trashed_at < CAST(strftime('%s', 'now', ?) AS INTEGER)",
    )
    .bind(&cutoff)
    .execute(&mut *transaction)
    .await
    .map_err(catalog_error)?;

    let mut tables = Vec::new();
    for (table, key) in JOURNALED_TABLES {
        let columns = table_columns(&mut transaction, table)
            .await
            .map_err(catalog_error)?;
        if !columns.is_empty() {
            tables.push((table, key, columns));
        }
    }

    for id in trashed {
        let Some(path): Option<String> =
            sqlx::query_scalar("SELECT path FROM media_items WHERE id = ?")
                .bind(id)
                .fetch_optional(&mut *transaction)
                .await
                .map_err(catalog_error)?
        else {
            continue;
        };
        // A path trashed again replaces whatever an earlier trash journaled.
        expired.extend(
            sqlx::query_scalar::<_, String>(sqlx::AssertSqlSafe(format!(
                "{UNUSED_ORIGINALS} AND path = ?"
            )))
            .bind(&path)
            .fetch_all(&mut *transaction)
            .await
            .map_err(catalog_error)?,
        );
        sqlx::query("DELETE FROM trash_journal WHERE path = ?")
            .bind(&path)
            .execute(&mut *transaction)
            .await
            .map_err(catalog_error)?;
        for (table, key, columns) in &tables {
            let fields = columns
                .iter()
                .map(|c| format!("'{c}', \"{c}\""))
                .collect::<Vec<_>>()
                .join(", ");
            // Table and column names come from JOURNALED_TABLES and the schema, never from input.
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "INSERT INTO trash_journal (media_id, path, tbl, row_json, trashed_at)
                 SELECT ?1, ?2, '{table}', json_object({fields}), CAST(strftime('%s', 'now') AS INTEGER)
                 FROM \"{table}\" WHERE \"{key}\" = ?1"
            )))
            .bind(id)
            .bind(&path)
            .execute(&mut *transaction)
            .await
            .map_err(catalog_error)?;
        }
        sqlx::query("DELETE FROM media_items WHERE id = ?")
            .bind(id)
            .execute(&mut *transaction)
            .await
            .map_err(|e| CommandError::database(format!("could not delete catalog row: {}", e)))?;
    }
    transaction.commit().await.map_err(|e| {
        CommandError::database(format!("could not commit the catalog update: {}", e))
    })?;
    Ok(expired)
}

/// The file modified time each of `paths` had when it was trashed, so Undo can
/// tell the trashed file from a different one now sitting at the same path.
pub(crate) async fn journaled_mtimes(
    db: &sqlx::SqlitePool,
    paths: &[String],
) -> Result<std::collections::HashMap<String, i64>, CommandError> {
    let mut mtimes = std::collections::HashMap::new();
    for path in paths {
        let mtime: Option<i64> = sqlx::query_scalar(
            "SELECT json_extract(row_json, '$.modified_at') FROM trash_journal
             WHERE tbl = 'media_items' AND path = ?",
        )
        .bind(path)
        .fetch_optional(db)
        .await?
        .flatten();
        if let Some(mtime) = mtime {
            mtimes.insert(path.clone(), mtime);
        }
    }
    Ok(mtimes)
}

/// Items trashed through the library that can still be restored, newest first.
pub(crate) async fn trash_history(
    db: &sqlx::SqlitePool,
) -> Result<Vec<TrashHistoryItem>, CommandError> {
    let rows: Vec<(String, String, i64, i64)> = sqlx::query_as(
        "SELECT path,
                COALESCE(json_extract(row_json, '$.name'), ''),
                COALESCE(json_extract(row_json, '$.size'), 0),
                MAX(trashed_at)
         FROM trash_journal
         WHERE tbl = 'media_items'
           AND trashed_at >= CAST(strftime('%s', 'now', ?) AS INTEGER)
           AND path NOT IN (SELECT path FROM media_items)
         GROUP BY path
         HAVING MAX(CASE WHEN COALESCE(json_extract(row_json, '$.hidden'), 0) != 0 THEN trashed_at ELSE -1 END) < MAX(trashed_at)
         ORDER BY MAX(trashed_at) DESC LIMIT 200",
    )
    .bind(format!("-{TRASH_JOURNAL_DAYS} days"))
    .fetch_all(db)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(path, name, size, trashed_at)| TrashHistoryItem {
            path,
            name,
            size,
            trashed_at,
            expires_at: trashed_at + TRASH_JOURNAL_DAYS * 86_400,
        })
        .collect())
}

/// Put back the journaled catalog rows for files Undo returned to `paths`.
/// If the file was re-imported meanwhile, its albums, tags and edits attach to
/// that row. Rows whose album or tag was deleted since are skipped.
pub(crate) async fn restore_journaled_rows(
    db: &sqlx::SqlitePool,
    paths: &[String],
) -> Result<(), CommandError> {
    let catalog_error =
        |e: sqlx::Error| CommandError::database(format!("could not restore catalog rows: {}", e));
    let mut transaction = db.begin().await.map_err(catalog_error)?;
    let mut tables = Vec::new();
    for (table, key) in JOURNALED_TABLES {
        let columns = table_columns(&mut transaction, table)
            .await
            .map_err(catalog_error)?;
        if !columns.is_empty() {
            tables.push((table, key, columns));
        }
    }
    for path in paths {
        for (table, key, columns) in &tables {
            let (table, key) = (*table, *key);
            let target: Option<String> = if table == "media_items" {
                None
            } else {
                // Dependents attach to whichever row now holds the path.
                match sqlx::query_scalar("SELECT id FROM media_items WHERE path = ?")
                    .bind(path)
                    .fetch_optional(&mut *transaction)
                    .await
                    .map_err(catalog_error)?
                {
                    Some(id) => Some(id),
                    None => break,
                }
            };
            let values = columns
                .iter()
                .map(|c| {
                    if target.is_some() && c == key {
                        "?2".to_string()
                    } else {
                        format!("json_extract(row_json, '$.\"{c}\"')")
                    }
                })
                .collect::<Vec<_>>()
                .join(", ");
            let names = columns
                .iter()
                .map(|c| format!("\"{c}\""))
                .collect::<Vec<_>>()
                .join(", ");
            let still_exists = match table {
                "album_items" => {
                    " AND json_extract(row_json, '$.album_id') IN (SELECT id FROM albums)"
                }
                "media_tags" => " AND json_extract(row_json, '$.tag_id') IN (SELECT id FROM tags)",
                // A path already back in the catalog keeps its row.
                "media_items" => " AND NOT EXISTS (SELECT 1 FROM media_items WHERE path = ?1)",
                _ => "",
            };
            // Table and column names come from JOURNALED_TABLES and the schema, never from input.
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "INSERT OR IGNORE INTO \"{table}\" ({names})
                 SELECT {values} FROM trash_journal WHERE path = ?1 AND tbl = '{table}'{still_exists}"
            )))
            .bind(path)
            .bind(target.as_deref())
            .execute(&mut *transaction)
            .await
            .map_err(catalog_error)?;
        }
        // Keep the journal if the item row could not be recreated, so nothing is lost.
        sqlx::query(
            "DELETE FROM trash_journal WHERE path = ?1 AND EXISTS (SELECT 1 FROM media_items WHERE path = ?1)",
        )
        .bind(path)
        .execute(&mut *transaction)
        .await
        .map_err(catalog_error)?;
    }
    transaction.commit().await.map_err(catalog_error)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{remove_trashed_rows, restore_journaled_rows, trash_history};

    async fn catalog() -> sqlx::SqlitePool {
        let options = sqlx::sqlite::SqliteConnectOptions::new()
            .in_memory(true)
            .foreign_keys(true);
        let db = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(options)
            .await
            .expect("open catalog");
        sqlx::migrate!("./migrations")
            .run(&db)
            .await
            .expect("migrate");
        db
    }

    async fn count(db: &sqlx::SqlitePool, sql: &str) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_string()))
            .fetch_one(db)
            .await
            .expect("count")
    }

    /// The history list has no Touch ID lock, so Hidden names stay out of it.
    #[tokio::test]
    async fn trash_history_leaves_out_hidden_items() {
        let db = catalog().await;
        sqlx::query("INSERT INTO media_items (id, path, name, extension, kind, size, modified_at, created_at, updated_at, hidden) VALUES ('h1', '/lib/h.jpg', 'h.jpg', 'jpg', 'photo', 4, 1, 1, 1, 1)")
            .execute(&db)
            .await
            .expect("insert");
        remove_trashed_rows(&db, &["h1".to_string()])
            .await
            .expect("trash rows");
        assert!(trash_history(&db).await.expect("history").is_empty());
    }

    #[tokio::test]
    async fn trash_history_hides_item_trashed_visible_then_hidden() {
        let db = catalog().await;
        sqlx::query("INSERT INTO media_items (id, path, name, extension, kind, size, modified_at, created_at, updated_at, hidden) VALUES ('h2', '/lib/h2.jpg', 'h2.jpg', 'jpg', 'photo', 4, 1, 1, 1, 0)")
            .execute(&db)
            .await
            .expect("insert visible");
        remove_trashed_rows(&db, &["h2".to_string()])
            .await
            .expect("trash visible");
        sqlx::query(
            "UPDATE trash_journal SET trashed_at = trashed_at - 10 WHERE path = '/lib/h2.jpg'",
        )
        .execute(&db)
        .await
        .expect("age visible entry");
        sqlx::query("INSERT INTO media_items (id, path, name, extension, kind, size, modified_at, created_at, updated_at, hidden) VALUES ('h2b', '/lib/h2.jpg', 'h2.jpg', 'jpg', 'photo', 4, 1, 1, 1, 1)")
            .execute(&db)
            .await
            .expect("insert hidden");
        remove_trashed_rows(&db, &["h2b".to_string()])
            .await
            .expect("trash hidden");
        assert!(trash_history(&db).await.expect("history").is_empty());
    }

    /// Undo after Trash must bring back albums, tags, rating, edit recipe and
    /// the edit original, not just the file.
    #[tokio::test]
    async fn undo_restores_catalog_state_of_a_trashed_item() {
        let db = catalog().await;
        for sql in [
            "INSERT INTO media_items (id, path, name, extension, kind, size, modified_at, created_at, updated_at, rating, favorite) VALUES ('m1', '/lib/a.jpg', 'a.jpg', 'jpg', 'photo', 4, 1, 1, 1, 4, 1)",
            "INSERT INTO albums (id, name, created_at, updated_at) VALUES ('al1', 'Trip', 1, 1)",
            "INSERT INTO album_items (album_id, media_id, added_at) VALUES ('al1', 'm1', 1)",
            "INSERT INTO tags (id, name, created_at) VALUES ('t1', 'beach', 1)",
            "INSERT INTO media_tags (media_id, tag_id) VALUES ('m1', 't1')",
            "INSERT INTO edit_backups (media_id, original_path, backup_path, size, created_at) VALUES ('m1', '/lib/a.jpg', '/originals/m1.jpg', 4, 1)",
        ] {
            sqlx::query(sql).execute(&db).await.expect(sql);
        }

        let expired = remove_trashed_rows(&db, &["m1".to_string()])
            .await
            .expect("trash rows");
        assert!(expired.is_empty(), "a fresh trash expires nothing");
        assert_eq!(count(&db, "SELECT COUNT(*) FROM media_items").await, 0);
        assert_eq!(count(&db, "SELECT COUNT(*) FROM album_items").await, 0);

        let history = trash_history(&db).await.expect("history");
        assert_eq!(history.len(), 1);
        assert_eq!((history[0].name.as_str(), history[0].size), ("a.jpg", 4));

        restore_journaled_rows(&db, &["/lib/a.jpg".to_string()])
            .await
            .expect("restore rows");
        assert!(trash_history(&db).await.expect("history").is_empty());
        assert_eq!(
            count(
                &db,
                "SELECT COUNT(*) FROM media_items WHERE id = 'm1' AND rating = 4 AND favorite = 1"
            )
            .await,
            1
        );
        assert_eq!(
            count(
                &db,
                "SELECT COUNT(*) FROM album_items WHERE media_id = 'm1'"
            )
            .await,
            1
        );
        assert_eq!(
            count(&db, "SELECT COUNT(*) FROM media_tags WHERE media_id = 'm1'").await,
            1
        );
        assert_eq!(
            count(
                &db,
                "SELECT COUNT(*) FROM edit_backups WHERE backup_path = '/originals/m1.jpg'"
            )
            .await,
            1
        );
        assert_eq!(count(&db, "SELECT COUNT(*) FROM trash_journal").await, 0);
    }

    /// If the file was re-imported under a new id before Undo, its albums
    /// attach to that row; an album deleted meanwhile is skipped.
    #[tokio::test]
    async fn undo_attaches_state_to_a_reimported_row_and_skips_deleted_albums() {
        let db = catalog().await;
        for sql in [
            "INSERT INTO media_items (id, path, name, extension, kind, size, modified_at, created_at, updated_at) VALUES ('m1', '/lib/a.jpg', 'a.jpg', 'jpg', 'photo', 4, 1, 1, 1)",
            "INSERT INTO albums (id, name, created_at, updated_at) VALUES ('keep', 'Keep', 1, 1), ('gone', 'Gone', 1, 1)",
            "INSERT INTO album_items (album_id, media_id, added_at) VALUES ('keep', 'm1', 1), ('gone', 'm1', 1)",
        ] {
            sqlx::query(sql).execute(&db).await.expect(sql);
        }
        remove_trashed_rows(&db, &["m1".to_string()])
            .await
            .expect("trash rows");
        for sql in [
            "DELETE FROM albums WHERE id = 'gone'",
            "INSERT INTO media_items (id, path, name, extension, kind, size, modified_at, created_at, updated_at) VALUES ('m2', '/lib/a.jpg', 'a.jpg', 'jpg', 'photo', 4, 1, 1, 1)",
        ] {
            sqlx::query(sql).execute(&db).await.expect(sql);
        }

        restore_journaled_rows(&db, &["/lib/a.jpg".to_string()])
            .await
            .expect("restore rows");
        assert_eq!(count(&db, "SELECT COUNT(*) FROM media_items").await, 1);
        assert_eq!(
            count(
                &db,
                "SELECT COUNT(*) FROM album_items WHERE media_id = 'm2' AND album_id = 'keep'"
            )
            .await,
            1
        );
        assert_eq!(count(&db, "SELECT COUNT(*) FROM album_items").await, 1);
    }

    /// Ids come from the path, so a file put back by hand and edited again reuses
    /// its old original's name. Expiry must not delete that live original, and a
    /// re-trash must hand back an original nothing uses any more.
    #[tokio::test]
    async fn expiry_keeps_live_originals_and_frees_replaced_ones() {
        let db = catalog().await;
        let item = |id: &str, path: &str| {
            format!("INSERT INTO media_items (id, path, name, extension, kind, size, modified_at, created_at, updated_at) VALUES ('{id}', '{path}', 'x.jpg', 'jpg', 'photo', 4, 1, 1, 1)")
        };
        let backup = |id: &str| {
            format!("INSERT INTO edit_backups (media_id, original_path, backup_path, size, created_at) VALUES ('{id}', '/lib/{id}.jpg', '/originals/{id}.jpg', 4, 1)")
        };
        let run = |sql: String| {
            let db = db.clone();
            async move {
                sqlx::query(sqlx::AssertSqlSafe(sql))
                    .execute(&db)
                    .await
                    .unwrap()
            }
        };
        let trash = |id: &str| {
            let (db, id) = (db.clone(), id.to_string());
            async move { remove_trashed_rows(&db, &[id]).await.unwrap() }
        };

        // m1: edited, trashed, put back by hand, edited again; its old entry expires.
        run(item("m1", "/lib/m1.jpg")).await;
        run(backup("m1")).await;
        trash("m1").await;
        run("UPDATE trash_journal SET trashed_at = 0".into()).await;
        run(item("m1", "/lib/m1.jpg")).await;
        run(backup("m1")).await;
        run(item("m2", "/lib/m2.jpg")).await;
        assert!(
            trash("m2").await.is_empty(),
            "live original of m1 must survive expiry"
        );

        // m3: edited, trashed, put back by hand without edits, trashed again.
        run(item("m3", "/lib/m3.jpg")).await;
        run(backup("m3")).await;
        trash("m3").await;
        run(item("m3", "/lib/m3.jpg")).await;
        assert_eq!(trash("m3").await, vec!["/originals/m3.jpg".to_string()]);
    }
}

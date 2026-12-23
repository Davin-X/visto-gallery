//! The folders the library is made of, and whether each can still be read.

use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::Path;

use sqlx::{Row, SqlitePool};
use tauri::State;

use super::{inferred_folder_root, LibraryFolder};
use crate::errors::CommandError;

/// Record that a source was walked completely.
pub(super) async fn mark_scanned(db: &SqlitePool, root: &str) -> Result<(), CommandError> {
    sqlx::query("UPDATE library_folders SET last_scanned_at = ? WHERE path = ?")
        .bind(crate::clock::now_millis())
        .bind(root)
        .execute(db)
        .await?;
    super::backfill_durations(db).await?;
    Ok(())
}

/// `(available, access_denied)`. A folder macOS refuses to open is still there,
/// so it must not be reported (or relinked) as missing.
fn folder_access(path: &str) -> (bool, bool) {
    match std::fs::read_dir(path) {
        Ok(_) => (true, false),
        Err(error) => (false, error.kind() == ErrorKind::PermissionDenied),
    }
}

fn folder_entry(
    path: String,
    name: String,
    item_count: i64,
    total_size: i64,
    last_scanned_at: Option<i64>,
) -> LibraryFolder {
    let (available, access_denied) = folder_access(&path);
    LibraryFolder {
        path,
        name,
        item_count,
        total_size,
        available,
        access_denied,
        last_scanned_at,
    }
}

/// List the folders the library is made of.
///
/// Explicitly imported folders come from `library_folders`. Items imported
/// before folder tracking existed are folded into [`inferred_folder_root`]
/// buckets, and each item is counted exactly once under the most specific
/// folder that contains it.
#[tauri::command]
pub async fn get_library_folders(
    catalog: State<'_, crate::Catalog>,
) -> Result<Vec<LibraryFolder>, CommandError> {
    let db = super::get_db(&catalog)?;
    get_library_folders_inner(&db).await
}

pub(crate) async fn get_library_folders_inner(
    db: &SqlitePool,
) -> Result<Vec<LibraryFolder>, CommandError> {
    let scanned: HashMap<String, Option<i64>> =
        sqlx::query_as("SELECT path, last_scanned_at FROM library_folders")
            .fetch_all(db)
            .await?
            .into_iter()
            .collect();
    let mut registered: Vec<String> = scanned.keys().cloned().collect();
    registered.sort();

    let rows = sqlx::query("SELECT path, size FROM media_items WHERE hidden = 0")
        .fetch_all(db)
        .await?;

    // One pass over the catalog: each item lands in exactly one folder.
    let mut registered_sorted = registered.clone();
    registered_sorted.sort_by_key(|a| std::cmp::Reverse(a.len()));

    let mut tallies: HashMap<String, (i64, i64)> = HashMap::new();
    for row in &rows {
        let item_path: String = row.get("path");
        let size: i64 = row.get("size");

        let owner = registered_sorted
            .iter()
            .find(|root| super::path_is_inside(&item_path, root))
            .cloned()
            .or_else(|| inferred_folder_root(&item_path));

        if let Some(folder) = owner {
            let tally = tallies.entry(folder).or_insert((0, 0));
            tally.0 += 1;
            tally.1 += size;
        }
    }

    let mut folders: Vec<LibraryFolder> = tallies
        .into_iter()
        .map(|(path, (item_count, total_size))| {
            let name = Path::new(&path)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| path.clone());
            let last_scanned_at = scanned.get(&path).copied().flatten();
            folder_entry(path, name, item_count, total_size, last_scanned_at)
        })
        .collect();

    // Keep explicitly imported folders visible even when they are empty, so a
    // stale/missing entry can still be removed.
    for root in &registered {
        if !folders.iter().any(|folder| &folder.path == root) {
            let name = Path::new(root)
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| root.clone());
            let last_scanned_at = scanned.get(root).copied().flatten();
            folders.push(folder_entry(root.clone(), name, 0, 0, last_scanned_at));
        }
    }

    folders.sort_by(|a, b| {
        b.item_count
            .cmp(&a.item_count)
            .then_with(|| a.path.to_lowercase().cmp(&b.path.to_lowercase()))
    });
    Ok(folders)
}

#[cfg(test)]
mod tests {
    #[cfg(unix)]
    use super::folder_access;

    #[cfg(unix)]
    #[test]
    fn tells_a_denied_folder_from_a_missing_one() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("visto-access-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.to_str().unwrap();
        assert_eq!(folder_access(path), (true, false));
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o000)).unwrap();
        assert_eq!(folder_access(path), (false, true));
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
        std::fs::remove_dir(&dir).unwrap();
        assert_eq!(folder_access(path), (false, false));
    }
}

use crate::errors::CommandError;
use std::path::Path;
use tauri::State;

/// Only files opened with the app this session, or catalogued ones, may reach `open`.
async fn ensure_known_path(
    path: &str,
    catalog: &crate::Catalog,
    grants: &crate::commands::GrantedPaths,
) -> Result<(), CommandError> {
    // Media only: a grant can cover a folder, and `open` would run a script in it.
    // Resolved first, so a link named like a photo cannot point at something else.
    let is_media = Path::new(path).canonicalize().is_ok_and(|real| {
        real.extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| crate::media_kind::is_media_file(&ext.to_lowercase()))
    });
    if is_media && grants.covers(Path::new(path)) {
        return Ok(());
    }
    let db = catalog.pool()?;
    let exists: Option<String> = sqlx::query_scalar("SELECT path FROM media_items WHERE path = ?")
        .bind(path)
        .fetch_optional(&db)
        .await?;
    if exists.is_none() {
        return Err(CommandError::path(
            "Path is not part of the catalog.".to_string(),
        ));
    }
    Ok(())
}

#[tauri::command]
pub async fn reveal_in_finder(
    path: String,
    catalog: State<'_, crate::Catalog>,
    state: State<'_, crate::AppState>,
) -> Result<(), CommandError> {
    ensure_known_path(&path, &catalog, &state.grants).await?;
    let status = std::process::Command::new("open")
        .arg("-R")
        .arg(&path)
        .status()
        .map_err(|e| CommandError::io(format!("Could not reveal {}: {}", path, e)))?;
    // `open` exits non-zero when the file is gone, e.g. on an unplugged drive.
    if !status.success() {
        return Err(CommandError::io(format!("Could not reveal {}.", path)));
    }
    Ok(())
}

#[tauri::command]
pub async fn open_file(
    path: String,
    catalog: State<'_, crate::Catalog>,
    state: State<'_, crate::AppState>,
) -> Result<(), CommandError> {
    ensure_known_path(&path, &catalog, &state.grants).await?;
    let status = std::process::Command::new("open")
        .arg(&path)
        .status()
        .map_err(|e| CommandError::io(format!("Could not open {}: {}", path, e)))?;
    // `open` exits non-zero when the file is gone or no app can open it.
    if !status.success() {
        return Err(CommandError::io(format!("Could not open {}.", path)));
    }
    Ok(())
}

fn is_photo(path: &str) -> bool {
    Path::new(path).canonicalize().is_ok_and(|real| {
        real.extension()
            .and_then(|ext| ext.to_str())
            .map(str::to_lowercase)
            .is_some_and(|ext| {
                crate::media_kind::is_media_file(&ext)
                    && crate::media_kind::kind_for_ext(&ext) != crate::media_kind::MediaKind::Video
            })
    })
}

/// Put the picture itself on the clipboard, as Preview's Copy does.
#[tauri::command]
pub async fn copy_image(
    path: String,
    catalog: State<'_, crate::Catalog>,
    state: State<'_, crate::AppState>,
) -> Result<(), CommandError> {
    ensure_known_path(&path, &catalog, &state.grants).await?;
    if !is_photo(&path) {
        return Err(CommandError::invalid("Only photos can be copied."));
    }
    tokio::task::spawn_blocking(move || write_pasteboard_image(&path))
        .await
        .map_err(|e| CommandError::internal(format!("Copy worker failed: {e}")))?
}

#[cfg(target_os = "macos")]
fn write_pasteboard_image(path: &str) -> Result<(), CommandError> {
    use objc2::msg_send;
    use objc2::rc::{autoreleasepool, Allocated, Retained};
    use objc2::runtime::{AnyClass, AnyObject};
    use objc2_foundation::{NSArray, NSString};

    #[link(name = "AppKit", kind = "framework")]
    extern "C" {}

    let failed = || CommandError::io(format!("Could not copy {path}."));
    autoreleasepool(|_| {
        let image_class = AnyClass::get(c"NSImage").ok_or_else(failed)?;
        let board_class = AnyClass::get(c"NSPasteboard").ok_or_else(failed)?;
        // SAFETY: documented AppKit selectors with matching argument and return types.
        unsafe {
            let alloc: Allocated<AnyObject> = msg_send![image_class, alloc];
            let image: Option<Retained<AnyObject>> =
                msg_send![alloc, initWithContentsOfFile: &*NSString::from_str(path)];
            // Read the file first: a failure must leave the clipboard as it was.
            let image = image.ok_or_else(failed)?;
            let board: Option<Retained<AnyObject>> = msg_send![board_class, generalPasteboard];
            let board = board.ok_or_else(failed)?;
            let _: isize = msg_send![&*board, clearContents];
            let objects = NSArray::from_slice(&[&*image]);
            let written: bool = msg_send![&*board, writeObjects: &*objects];
            written.then_some(()).ok_or_else(failed)
        }
    })
}

#[cfg(not(target_os = "macos"))]
fn write_pasteboard_image(_path: &str) -> Result<(), CommandError> {
    Err(CommandError::internal("Copy image needs macOS."))
}

/// A file opened from outside the library may go to the Trash only when it was
/// opened by name, and only when no catalog row would be left pointing at it.
async fn ensure_trashable_opened_file(
    path: &str,
    db: &sqlx::SqlitePool,
    grants: &crate::commands::GrantedPaths,
) -> Result<(), CommandError> {
    let file = Path::new(path);
    let is_regular = std::fs::symlink_metadata(file).is_ok_and(|meta| meta.is_file());
    let is_media = file
        .extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| crate::media_kind::is_media_file(&ext.to_lowercase()));
    if !(is_regular && is_media && grants.is_exact(file)) {
        return Err(CommandError::path(
            "Only a photo or video you opened can be moved to the Trash.",
        ));
    }
    let catalogued: Option<String> =
        sqlx::query_scalar("SELECT path FROM media_items WHERE path = ?")
            .bind(path)
            .fetch_optional(db)
            .await?;
    if catalogued.is_some() {
        return Err(CommandError::path(
            "This file is in your library. Move it to the Trash from there.",
        ));
    }
    Ok(())
}

#[tauri::command]
pub async fn trash_opened_file(
    path: String,
    catalog: State<'_, crate::Catalog>,
    state: State<'_, crate::AppState>,
) -> Result<(), CommandError> {
    ensure_trashable_opened_file(&path, &catalog.pool()?, &state.grants).await?;
    tokio::task::spawn_blocking(move || super::trash_external_paths(&[path]))
        .await
        .map_err(|e| CommandError::internal(format!("Trash task failed: {e}")))?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn only_granted_media_files_skip_the_catalog() {
        let dir = std::env::temp_dir().join(format!("visto-finder-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (photo, script) = (dir.join("a.JPG"), dir.join("b.command"));
        std::fs::write(&photo, b"x").unwrap();
        std::fs::write(&script, b"x").unwrap();
        let catalog = crate::Catalog::default();
        let grants = crate::commands::GrantedPaths::default();
        let allowed = |path: &Path| {
            let path = path.to_str().unwrap().to_string();
            let (catalog, grants) = (&catalog, &grants);
            async move { ensure_known_path(&path, catalog, grants).await.is_ok() }
        };

        assert!(!allowed(&photo).await);
        grants.grant([&dir]);
        assert!(allowed(&photo).await);
        assert!(!allowed(&script).await);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn only_a_file_opened_by_name_and_not_catalogued_can_be_trashed() {
        let dir = std::env::temp_dir().join(format!("visto-trash-open-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let photo = dir.join("a.jpg");
        std::fs::write(&photo, b"x").unwrap();
        let path = photo.to_str().unwrap();
        let db = sqlx::SqlitePool::connect("sqlite::memory:").await.unwrap();
        sqlx::query("CREATE TABLE media_items (path TEXT)")
            .execute(&db)
            .await
            .unwrap();
        let grants = crate::commands::GrantedPaths::default();
        let check = || ensure_trashable_opened_file(path, &db, &grants);

        // A folder grant is not enough.
        grants.grant([&dir]);
        assert!(check().await.is_err());
        grants.grant([&photo]);
        assert!(check().await.is_ok());
        sqlx::query("INSERT INTO media_items VALUES (?)")
            .bind(path)
            .execute(&db)
            .await
            .unwrap();
        assert!(check().await.is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}

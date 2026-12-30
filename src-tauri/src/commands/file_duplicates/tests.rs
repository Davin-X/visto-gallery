#[cfg(unix)]
use super::require_folder;
use super::{
    compare_keeper_name, compare_keeper_paths, is_walkable, path_is_inside, remove_catalog_rows,
    validate_trash_target, walk_scope, walk_stop_reason, MAX_WALKED_FILES,
};
use std::sync::atomic::AtomicBool;
use walkdir::WalkDir;

fn scratch_dir(name: &str) -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "visto-file-duplicates-{}-{name}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&path);
    std::fs::create_dir_all(&path).expect("create scratch folder");
    path
}

fn write(path: &std::path::Path, contents: &[u8]) {
    std::fs::create_dir_all(path.parent().expect("parent")).expect("create parent");
    std::fs::write(path, contents).expect("write file");
}

#[test]
fn the_walk_skips_hidden_packages_and_developer_folders() {
    let root = scratch_dir("walk");
    write(&root.join("shoot/a.jpg"), b"aaaa");
    write(&root.join("shoot/sub/b.jpg"), b"aaaa");
    write(&root.join("shoot/.DS_Store"), b"x");
    write(&root.join("shoot/.hidden/c.jpg"), b"aaaa");
    write(&root.join("shoot/node_modules/d.js"), b"aaaa");
    write(&root.join("shoot/App.app/Contents/e"), b"aaaa");
    write(&root.join("shoot/empty.txt"), b"");

    let cancel = AtomicBool::new(false);
    let prefix = root.to_string_lossy().into_owned();
    let mut files: Vec<String> = walk_scope(&root, &cancel)
        .0
        .into_iter()
        .map(|(path, _)| path.trim_start_matches(&prefix).replace('\\', "/"))
        .collect();
    files.sort();

    assert_eq!(files, ["/shoot/a.jpg", "/shoot/sub/b.jpg"]);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_root_itself_is_always_walked() {
    let root = scratch_dir("root");
    write(&root.join("file.txt"), b"content");

    let entries: Vec<walkdir::DirEntry> = WalkDir::new(&root)
        .into_iter()
        .filter_entry(is_walkable)
        .filter_map(Result::ok)
        .collect();
    // Root plus the file it holds; a hidden root would otherwise prune
    // everything the user asked for.
    assert_eq!(entries.len(), 2);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn containment_stops_at_the_folder_boundary() {
    assert!(path_is_inside("/shoots/rain/a.jpg", "/shoots/rain"));
    assert!(path_is_inside("/shoots/rain/sub/b.jpg", "/shoots/rain/"));
    assert!(!path_is_inside("/shoots/rain-2024/a.jpg", "/shoots/rain"));
    assert!(!path_is_inside("/shoots/rainbow/a.jpg", "/shoots/rain"));
    assert!(path_is_inside("/tmp/a", "/"));
}

#[test]
fn cancel_stops_the_walk() {
    let root = scratch_dir("cancel");
    write(&root.join("a.bin"), b"aaaa");
    let cancel = AtomicBool::new(true);
    assert!(walk_scope(&root, &cancel).0.is_empty());
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn the_walk_limit_is_reported_rather_than_silently_sampled() {
    // The limit is far too large to fill in a test, so exercise the check
    // itself plus the complete-walk case it must stay quiet for.
    assert_eq!(walk_stop_reason(MAX_WALKED_FILES as usize - 1), None);
    let reason = walk_stop_reason(MAX_WALKED_FILES as usize).expect("limit message");
    assert!(reason.contains(&MAX_WALKED_FILES.to_string()));

    let root = scratch_dir("limit");
    write(&root.join("a.bin"), b"aaaa");
    assert_eq!(walk_scope(&root, &AtomicBool::new(false)).1, None);
    let _ = std::fs::remove_dir_all(&root);
}

#[test]
fn keeper_name_prefers_original_over_copy_suffix() {
    // "sample1.jp2" should be preferred over "sample1 copy 2.jp2"
    assert_eq!(
        compare_keeper_name("sample1.jp2", "sample1 copy 2.jp2"),
        std::cmp::Ordering::Less
    );
    assert_eq!(
        compare_keeper_name("sample1 copy 2.jp2", "sample1.jp2"),
        std::cmp::Ordering::Greater
    );
}

#[test]
fn keeper_name_prefers_shorter_when_both_have_or_lack_copy() {
    // Neither has " copy " -> shorter wins
    assert_eq!(
        compare_keeper_name("a.jpg", "aa.jpg"),
        std::cmp::Ordering::Less
    );
    // Both have " copy " -> shorter wins
    assert_eq!(
        compare_keeper_name("a copy 2.jpg", "aa copy 3.jpg"),
        std::cmp::Ordering::Less
    );
}

#[test]
fn keeper_name_falls_back_to_alphabetical() {
    // Same length, neither has " copy "
    assert_eq!(
        compare_keeper_name("a.jpg", "b.jpg"),
        std::cmp::Ordering::Less
    );
    // Same length, both have " copy "
    assert_eq!(
        compare_keeper_name("a copy 2.jpg", "b copy 2.jpg"),
        std::cmp::Ordering::Less
    );
}

#[test]
fn keeper_name_beats_depth_within_a_group() {
    // An original one folder down still beats a "copy" at the root.
    assert_eq!(
        compare_keeper_paths("/shoot/session/a.jpg", "/shoot/a copy.jpg"),
        std::cmp::Ordering::Less
    );
    // Same name: the copy nearer the root is the one to keep.
    assert_eq!(
        compare_keeper_paths("/shoot/b.jpg", "/shoot/session/b.jpg"),
        std::cmp::Ordering::Less
    );
}

#[test]
fn keeper_name_catches_finder_copy_suffix() {
    // macOS Finder names first duplicate as "name copy.ext"
    assert_eq!(
        compare_keeper_name("file.jp2", "file copy.jp2"),
        std::cmp::Ordering::Less
    );
    assert_eq!(
        compare_keeper_name("file copy.jp2", "file.jp2"),
        std::cmp::Ordering::Greater
    );
}

#[test]
fn trash_targets_must_be_regular_files_inside_the_scope() {
    let root = scratch_dir("trash-targets");
    let file = root.join("a.jpg");
    write(&file, b"aaaa");
    let scope = root.to_string_lossy();

    assert!(validate_trash_target(file.to_str().expect("utf-8 path"), &scope).is_ok());
    // A file outside the folder that was scanned.
    assert!(validate_trash_target("/etc/hosts", &scope).is_err());

    // A package or folder is not a file...
    let folder = root.join("sub");
    std::fs::create_dir_all(&folder).expect("create folder");
    assert!(validate_trash_target(folder.to_str().expect("utf-8 path"), &scope).is_err());

    // ...and a symlink is never followed, even inside the scope.
    #[cfg(unix)]
    {
        let link = root.join("link.jpg");
        std::os::unix::fs::symlink(&file, &link).expect("create symlink");
        assert!(validate_trash_target(link.to_str().expect("utf-8 path"), &scope).is_err());
    }

    let _ = std::fs::remove_dir_all(&root);
}

#[tokio::test]
async fn only_catalogued_trashed_paths_leave_the_catalog() {
    let db = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("open in-memory catalog");
    sqlx::query("CREATE TABLE media_items (id TEXT PRIMARY KEY, path TEXT NOT NULL)")
        .execute(&db)
        .await
        .expect("create media table");
    sqlx::raw_sql(concat!(
        "CREATE TABLE edit_backups (media_id TEXT, backup_path TEXT);",
        include_str!("../../../migrations/017_trash_journal.sql")
    ))
    .execute(&db)
    .await
    .expect("create edit backups and trash journal");
    for (id, path) in [
        ("a", "/shoot/a.jpg"),
        ("b", "/shoot/b.jpg"),
        ("c", "/other/c.jpg"),
    ] {
        sqlx::query("INSERT INTO media_items (id, path) VALUES (?, ?)")
            .bind(id)
            .bind(path)
            .execute(&db)
            .await
            .expect("insert media row");
    }

    let removed = remove_catalog_rows(&db, &["/shoot/a.jpg".to_string()])
        .await
        .expect("remove matched rows");
    assert_eq!(removed, ["a"]);

    let left: Vec<String> = sqlx::query_scalar("SELECT id FROM media_items ORDER BY id")
        .fetch_all(&db)
        .await
        .expect("read remaining rows");
    assert_eq!(left, ["b", "c"]);
}

#[cfg(unix)]
#[test]
fn a_symlinked_folder_is_scanned_without_leaving_it() {
    let base = scratch_dir("linked-root");
    write(&base.join("real/a.jpg"), b"aaaa");
    write(&base.join("outside/b.jpg"), b"aaaa");
    std::os::unix::fs::symlink(base.join("outside"), base.join("real/elsewhere"))
        .expect("link inside the folder");
    let link = base.join("link");
    std::os::unix::fs::symlink(base.join("real"), &link).expect("link to the folder");

    assert!(require_folder(&link).is_ok());
    assert!(require_folder(&link.join("a.jpg")).is_err());

    // Paths keep the link's name, as the catalog stores them, and only the
    // chosen folder's own link is followed.
    let files = walk_scope(&link, &AtomicBool::new(false)).0;
    let expected = link.join("a.jpg").to_string_lossy().into_owned();
    assert_eq!(files, [(expected.clone(), 4)]);
    assert!(validate_trash_target(&expected, &link.to_string_lossy()).is_ok());

    let _ = std::fs::remove_dir_all(&base);
}

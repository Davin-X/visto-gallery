use super::*;

/// What adding a folder as separate sources would cover.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SourceSplit {
    /// Immediate, non-hidden subfolders, sorted. Each becomes its own source.
    pub subfolders: Vec<String>,
    /// Media files directly in the folder. Splitting skips them.
    pub loose_media_count: usize,
}

/// Symlinked folders are skipped so a link cannot pull a folder from outside
/// the picked one into the library.
pub(crate) fn split_source_folder(root: &Path) -> std::io::Result<SourceSplit> {
    let mut subfolders = Vec::new();
    let mut loose_media_count = 0;
    for entry in std::fs::read_dir(root)?.filter_map(Result::ok) {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        let path = entry.path();
        if kind.is_dir() && !entry.file_name().to_string_lossy().starts_with('.') {
            subfolders.push(path.to_string_lossy().into_owned());
        } else if kind.is_file()
            && !super::super::is_apple_double(&path)
            && path
                .extension()
                .and_then(|ext| ext.to_str())
                .is_some_and(|ext| is_media_file(&ext.to_lowercase()))
        {
            loose_media_count += 1;
        }
    }
    subfolders.sort();
    Ok(SourceSplit {
        subfolders,
        loose_media_count,
    })
}

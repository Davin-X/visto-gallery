//! Dry run of a batch export: what each file becomes, before anything is written
//! to the folder the user picked.

use super::*;
use std::path::Path;

/// Files actually rendered; the rest are only checked for existence.
const SAMPLE: usize = 6;

/// Replace each renderer-supplied path with the catalog's, rejecting unknown ids.
pub(super) async fn resolve_from_catalog(
    db: &sqlx::SqlitePool,
    items: Vec<BatchExportItem>,
) -> Result<(Vec<BatchExportItem>, Vec<BatchExportError>), CommandError> {
    if items.is_empty() {
        return Ok((items, Vec::new()));
    }
    let mut query = sqlx::QueryBuilder::new("SELECT id, path FROM media_items WHERE id IN (");
    {
        let mut separated = query.separated(", ");
        for item in &items {
            separated.push_bind(&item.id);
        }
    }
    query.push(")");
    let rows = query.build().fetch_all(db).await?;
    let paths = rows
        .into_iter()
        .map(|row| (row.get("id"), row.get("path")))
        .collect();
    Ok(resolve_batch_items(items, &paths))
}

#[tauri::command]
pub async fn preview_batch_export(
    request: BatchExportRequest,
    catalog: State<'_, crate::Catalog>,
) -> Result<Vec<BatchPreviewRow>, CommandError> {
    let db = super::get_db(&catalog)?;
    let (items, rejected) = resolve_from_catalog(&db, request.items.clone()).await?;
    tauri::async_runtime::spawn_blocking(move || {
        let mut rows: Vec<BatchPreviewRow> = rejected
            .into_iter()
            .map(|failure| BatchPreviewRow::failed(failure.item_id, failure.error))
            .collect();
        rows.extend(preview_rows(&items, &request)?);
        Ok(rows)
    })
    .await
    .map_err(|e| CommandError::internal(format!("Batch preview stopped unexpectedly: {e}")))?
}

impl BatchPreviewRow {
    fn failed(id: String, error: String) -> Self {
        Self {
            id,
            output_size: None,
            changes: Vec::new(),
            error: Some(error),
        }
    }
}

/// One row per sampled item, plus one per later item whose file is missing.
fn preview_rows(
    items: &[BatchExportItem],
    request: &BatchExportRequest,
) -> Result<Vec<BatchPreviewRow>, CommandError> {
    let copies = request.format == "source"
        && request.max_dimension.is_none()
        && request.look.is_none()
        && !request.strip_metadata
        && !request.remove_location;
    let folder = std::env::temp_dir().join(format!("visto-batch-preview-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&folder)?;
    let quality = (request.quality * 100.0).round().clamp(1.0, 100.0) as u8;
    let never = std::sync::atomic::AtomicBool::new(false);

    let mut rows = Vec::new();
    for (position, item) in items.iter().enumerate() {
        let source = Path::new(&item.source_path);
        let size = match std::fs::metadata(source) {
            Ok(meta) if meta.is_file() => meta.len() as i64,
            _ => {
                rows.push(BatchPreviewRow::failed(
                    item.id.clone(),
                    "The original file cannot be read (moved or offline).".into(),
                ));
                continue;
            }
        };
        if position >= SAMPLE {
            continue;
        }
        // A plain copy is the source byte for byte; no need to write it out.
        if copies {
            rows.push(BatchPreviewRow {
                id: item.id.clone(),
                output_size: Some(size),
                changes: vec!["Copied unchanged".into()],
                error: None,
            });
            continue;
        }
        let (outputs, mut failed, _) = run_batch_export(
            std::slice::from_ref(item),
            request,
            &folder,
            quality,
            &never,
            |_, _| {},
        );
        rows.push(match outputs.first() {
            Some(output) => {
                let output = Path::new(output);
                BatchPreviewRow {
                    id: item.id.clone(),
                    output_size: std::fs::metadata(output).ok().map(|m| m.len() as i64),
                    changes: metadata_changes(source, output),
                    error: None,
                }
            }
            None => BatchPreviewRow::failed(
                item.id.clone(),
                failed
                    .pop()
                    .map(|failure| failure.error)
                    .unwrap_or_else(|| "This file could not be exported.".into()),
            ),
        });
    }
    let _ = std::fs::remove_dir_all(&folder);
    Ok(rows)
}

/// What the written file says compared with the original.
fn metadata_changes(source: &Path, output: &Path) -> Vec<String> {
    let before = crate::commands::media::extract_exif(source);
    let after = crate::commands::media::extract_exif(output);
    let fields = [
        (
            "Location",
            before.latitude.is_some(),
            after.latitude.is_some(),
        ),
        ("Camera", before.camera.is_some(), after.camera.is_some()),
        ("Lens", before.lens.is_some(), after.lens.is_some()),
        (
            "Capture date",
            before.captured_at.is_some(),
            after.captured_at.is_some(),
        ),
    ];
    let mut changes: Vec<String> = fields
        .iter()
        .filter_map(|&(name, had, has)| match (had, has) {
            (true, true) => Some(format!("{name} kept")),
            (true, false) => Some(format!("{name} removed")),
            (false, true) => Some(format!("{name} added")),
            (false, false) => None,
        })
        .collect();
    if crate::commands::xmp::sidecar_path(output).is_file() {
        changes.push("Writes an .xmp sidecar".into());
    }
    changes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn previews_size_and_missing_files_without_leaving_output() {
        let dir = std::env::temp_dir().join(format!("visto-preview-test-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("a.png");
        image::RgbImage::new(8, 8).save(&source).unwrap();
        let item = |id: &str, path: &Path| BatchExportItem {
            id: id.into(),
            source_path: path.to_string_lossy().into_owned(),
            index: 0,
            kind: None,
            date: None,
        };
        let request: BatchExportRequest = serde_json::from_value(serde_json::json!({
            "items": [], "outputFolder": "", "pattern": "{name}", "format": "jpeg",
            "quality": 0.8, "stripMetadata": true
        }))
        .unwrap();
        let rows = preview_rows(
            &[item("ok", &source), item("gone", &dir.join("none.png"))],
            &request,
        )
        .unwrap();
        assert!(rows[0].output_size.unwrap() > 0 && rows[0].error.is_none());
        assert!(rows[1].error.is_some());
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        std::fs::remove_dir_all(dir).unwrap();
    }
}

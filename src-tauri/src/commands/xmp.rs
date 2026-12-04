use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use tauri::State;
use ts_rs::TS;

use super::library::apply_item_tags;
use crate::errors::CommandError;

const MAX_XMP_BYTES: u64 = 2 * 1024 * 1024;
const LOCATION_CLEARED: &str = "vistogallery:LocationCleared";

#[derive(Debug, Clone, Default, PartialEq)]
pub struct XmpMetadata {
    pub captured_at: Option<i64>,
    pub title: Option<String>,
    pub keywords: Vec<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    /// The user cleared the location, as opposed to the sidecar never having had one.
    pub location_cleared: bool,
    /// Missing GPS says nothing. Without this or the mark above, an older photo sidecar means cleared.
    pub location_unstated: bool,
}

#[derive(Debug, Clone, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BatchMetadataRequest {
    pub item_ids: Vec<String>,
    /// When `Some`, sets `captured_at` (epoch ms, wall-clock UTC).
    pub captured_at: Option<i64>,
    /// When `Some`, sets `title` (empty/whitespace clears it).
    pub title: Option<String>,
    /// Keywords to apply according to `keywords_mode`.
    #[serde(default)]
    pub keywords: Vec<String>,
    /// `"add"` (default when keywords non-empty), `"replace"`, or `"remove"`.
    pub keywords_mode: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    #[serde(default)]
    pub clear_location: bool,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BatchMetadataFailure {
    pub item_id: String,
    pub path: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, TS)]
#[serde(rename_all = "camelCase")]
pub struct BatchMetadataResult {
    pub updated: usize,
    pub sidecars_written: usize,
    pub failed: Vec<BatchMetadataFailure>,
}

pub fn sidecar_path(media_path: &Path) -> PathBuf {
    media_path.with_extension("xmp")
}

fn xml_escape(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            _ => out.push(ch),
        }
    }
    out
}

fn xml_unescape(input: &str) -> String {
    input
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&amp;", "&")
}

/// Format epoch ms (wall-clock UTC, matching `parse_exif_datetime`) as ISO 8601.
fn format_xmp_datetime(ms: i64) -> Option<String> {
    // `parse_xmp_datetime` reads the epoch as "no date".
    if ms.div_euclid(1000) == 0 {
        return None;
    }
    let dt = time::OffsetDateTime::from_unix_timestamp(ms.div_euclid(1000)).ok()?;
    let fmt = time::macros::format_description!("[year]-[month]-[day]T[hour]:[minute]:[second]");
    dt.format(&fmt).ok()
}

/// Parse ISO 8601 date/time from XMP into wall-clock UTC epoch ms.
fn parse_xmp_datetime(text: &str) -> Option<i64> {
    let trimmed = text.trim();
    if let Some(head) = trimmed.get(..19) {
        let iso =
            time::macros::format_description!("[year]-[month]-[day]T[hour]:[minute]:[second]");
        let space =
            time::macros::format_description!("[year]-[month]-[day] [hour]:[minute]:[second]");
        if let Ok(dt) = time::PrimitiveDateTime::parse(head, iso)
            .or_else(|_| time::PrimitiveDateTime::parse(head, space))
        {
            let ts = dt.assume_utc().unix_timestamp();
            if ts != 0 {
                return Some(ts * 1000);
            }
        }
    }
    // Date-only fallback: YYYY-MM-DD
    if trimmed.len() == 10 {
        let date_fmt = time::macros::format_description!("[year]-[month]-[day]");
        if let Ok(d) = time::Date::parse(trimmed, date_fmt) {
            let dt = d.midnight().assume_utc();
            if dt.unix_timestamp() != 0 {
                return Some(dt.unix_timestamp() * 1000);
            }
        }
    }
    None
}

/// Format decimal degrees as XMP GPSCoordinate: `DD,MM.MMMMMM{N|S|E|W}`.
fn format_xmp_gps(value: f64, pos_hemisphere: char, neg_hemisphere: char) -> String {
    // Round before splitting, so 59.9999999 minutes carries into the degrees.
    let micro_minutes = (value.abs() * 60e6).round() as u64;
    let hemi = if value >= 0.0 || micro_minutes == 0 {
        pos_hemisphere
    } else {
        neg_hemisphere
    };
    let deg = micro_minutes / 60_000_000;
    let mins = (micro_minutes % 60_000_000) as f64 / 1e6;
    format!("{deg},{mins:.6}{hemi}")
}

/// Parse XMP GPSCoordinate (`DD,MM.mmN`, `DD,MM,SS.ssN`, or decimal degrees).
fn parse_xmp_gps(text: &str, is_lat: bool) -> Option<f64> {
    let trimmed = text.trim();
    if trimmed.is_empty() {
        return None;
    }

    let last = trimmed.chars().last()?;
    let (body, sign) = match last {
        'N' | 'n' | 'E' | 'e' => (&trimmed[..trimmed.len() - 1], 1.0),
        'S' | 's' | 'W' | 'w' => (&trimmed[..trimmed.len() - 1], -1.0),
        _ => (trimmed, 1.0),
    };

    let value = if body.contains(',') {
        let parts: Vec<&str> = body.split(',').collect();
        match parts.as_slice() {
            [deg_s, min_s] => {
                let deg: f64 = deg_s.trim().parse().ok()?;
                let min: f64 = min_s.trim().parse().ok()?;
                sign * (deg.abs() + min / 60.0)
            }
            [deg_s, min_s, sec_s] => {
                let deg: f64 = deg_s.trim().parse().ok()?;
                let min: f64 = min_s.trim().parse().ok()?;
                let sec: f64 = sec_s.trim().parse().ok()?;
                sign * (deg.abs() + min / 60.0 + sec / 3600.0)
            }
            _ => return None,
        }
    } else {
        let raw: f64 = body.trim().parse().ok()?;
        if matches!(last, 'S' | 's' | 'W' | 'w') {
            -raw.abs()
        } else {
            raw
        }
    };

    if !value.is_finite() {
        return None;
    }
    let limit = if is_lat { 90.0 } else { 180.0 };
    if value.abs() > limit {
        return None;
    }
    Some(value)
}

fn extract_tag_body<'a>(xml: &'a str, tag: &str) -> Option<&'a str> {
    let open = format!("<{tag}");
    let start = xml.find(&open)?;
    let after_open = &xml[start + open.len()..];
    let gt = after_open.find('>')?;
    // Self-closing tag has no body.
    if gt > 0 && after_open.as_bytes()[gt - 1] == b'/' {
        return None;
    }
    let content = &after_open[gt + 1..];
    let close = format!("</{tag}>");
    let end = content.find(&close)?;
    Some(&content[..end])
}

fn extract_attr(xml: &str, attr: &str) -> Option<String> {
    let needle = format!("{attr}=\"");
    let start = xml.find(&needle)?;
    let rest = &xml[start + needle.len()..];
    let end = rest.find('"')?;
    Some(xml_unescape(&rest[..end]))
}

fn extract_li_values(section: &str) -> Vec<String> {
    let mut values = Vec::new();
    let mut cursor = section;
    while let Some(pos) = cursor.find("<rdf:li") {
        let after = &cursor[pos + 7..];
        let Some(gt) = after.find('>') else { break };
        let body_start = &after[gt + 1..];
        let Some(end) = body_start.find("</rdf:li>") else {
            break;
        };
        let text = xml_unescape(body_start[..end].trim());
        if !text.is_empty() {
            values.push(text);
        }
        cursor = &body_start[end + 9..];
    }
    values
}

pub fn parse_xmp(xml: &str) -> XmpMetadata {
    let mut meta = XmpMetadata::default();

    for tag in [
        "xmp:CreateDate",
        "photoshop:DateCreated",
        "exif:DateTimeOriginal",
    ] {
        if let Some(raw) = extract_attr(xml, tag)
            .or_else(|| extract_tag_body(xml, tag).map(|s| xml_unescape(s.trim())))
        {
            if let Some(ms) = parse_xmp_datetime(&raw) {
                meta.captured_at = Some(ms);
                break;
            }
        }
    }

    if let Some(title_block) = extract_tag_body(xml, "dc:title") {
        if let Some(first) = extract_li_values(title_block).into_iter().next() {
            meta.title = Some(first);
        } else {
            let plain = xml_unescape(title_block.trim());
            if !plain.is_empty() && !plain.contains('<') {
                meta.title = Some(plain);
            }
        }
    }

    if let Some(subject_block) = extract_tag_body(xml, "dc:subject") {
        let mut seen = HashSet::new();
        for kw in extract_li_values(subject_block) {
            if seen.insert(kw.to_lowercase()) {
                meta.keywords.push(kw);
            }
        }
    }

    let lat_raw = extract_attr(xml, "exif:GPSLatitude")
        .or_else(|| extract_tag_body(xml, "exif:GPSLatitude").map(|s| xml_unescape(s.trim())));
    let lon_raw = extract_attr(xml, "exif:GPSLongitude")
        .or_else(|| extract_tag_body(xml, "exif:GPSLongitude").map(|s| xml_unescape(s.trim())));
    if let (Some(lat_s), Some(lon_s)) = (lat_raw, lon_raw) {
        if let (Some(lat), Some(lon)) = (parse_xmp_gps(&lat_s, true), parse_xmp_gps(&lon_s, false))
        {
            if !(lat == 0.0 && lon == 0.0) {
                meta.latitude = Some(lat);
                meta.longitude = Some(lon);
            }
        }
    }

    let mark = extract_attr(xml, LOCATION_CLEARED).filter(|_| meta.latitude.is_none());
    meta.location_cleared = mark.as_deref() == Some("True");
    meta.location_unstated = mark.as_deref() == Some("False");

    meta
}

pub fn render_xmp(meta: &XmpMetadata) -> String {
    let mut attrs = String::new();
    if let Some(ms) = meta.captured_at {
        if let Some(iso) = format_xmp_datetime(ms) {
            let escaped = xml_escape(&iso);
            attrs.push_str(&format!(
                "\n      xmp:CreateDate=\"{escaped}\"\n      photoshop:DateCreated=\"{escaped}\"\n      exif:DateTimeOriginal=\"{escaped}\""
            ));
        }
    }
    if let (Some(lat), Some(lon)) = (meta.latitude, meta.longitude) {
        let lat_s = format_xmp_gps(lat, 'N', 'S');
        let lon_s = format_xmp_gps(lon, 'E', 'W');
        // `parse_xmp` reads (0, 0) as "no location".
        if (lat_s.as_str(), lon_s.as_str()) != ("0,0.000000N", "0,0.000000E") {
            attrs.push_str(&format!(
                "\n      exif:GPSLatitude=\"{lat_s}\"\n      exif:GPSLongitude=\"{lon_s}\""
            ));
        }
    }

    if (meta.location_cleared || meta.location_unstated) && meta.latitude.is_none() {
        let mark = if meta.location_cleared {
            "True"
        } else {
            "False"
        };
        attrs.push_str(&format!(
            "\n      xmlns:vistogallery=\"urn:visto-gallery:xmp\"\n      {LOCATION_CLEARED}=\"{mark}\""
        ));
    }

    let mut children = String::new();
    if let Some(title) = meta
        .title
        .as_deref()
        .map(str::trim)
        .filter(|t| !t.is_empty())
    {
        children.push_str(&format!(
            "\n      <dc:title>\n        <rdf:Alt>\n          <rdf:li xml:lang=\"x-default\">{}</rdf:li>\n        </rdf:Alt>\n      </dc:title>",
            xml_escape(title)
        ));
    }
    if !meta.keywords.is_empty() {
        children.push_str("\n      <dc:subject>\n        <rdf:Bag>");
        for kw in &meta.keywords {
            let trimmed = kw.trim();
            if !trimmed.is_empty() {
                children.push_str(&format!(
                    "\n          <rdf:li>{}</rdf:li>",
                    xml_escape(trimmed)
                ));
            }
        }
        children.push_str("\n        </rdf:Bag>\n      </dc:subject>");
    }

    format!(
        "<?xpacket begin=\"\" id=\"W5M0MpCehiHzreSzNTczkc9d\"?>\n<x:xmpmeta xmlns:x=\"adobe:ns:meta/\">\n  <rdf:RDF xmlns:rdf=\"http://www.w3.org/1999/02/22-rdf-syntax-ns#\">\n    <rdf:Description rdf:about=\"\"\n      xmlns:dc=\"http://purl.org/dc/elements/1.1/\"\n      xmlns:xmp=\"http://ns.adobe.com/xap/1.0/\"\n      xmlns:exif=\"http://ns.adobe.com/exif/1.0/\"\n      xmlns:photoshop=\"http://ns.adobe.com/photoshop/1.0/\"{attrs}>{children}\n    </rdf:Description>\n  </rdf:RDF>\n</x:xmpmeta>\n<?xpacket end=\"w\"?>\n"
    )
}

pub fn read_xmp_sidecar(media_path: &Path) -> Option<XmpMetadata> {
    let xmp_path = sidecar_path(media_path);
    let meta = std::fs::metadata(&xmp_path).ok()?;
    if !meta.is_file() || meta.len() > MAX_XMP_BYTES {
        return None;
    }
    let content = std::fs::read_to_string(&xmp_path).ok()?;
    Some(parse_xmp(&content))
}

/// The sidecar's metadata if VistoGallery wrote the file, `None` if there is no sidecar, and an
/// error if replacing it would drop data written by another app.
fn read_own_sidecar(media_path: &Path) -> Result<Option<XmpMetadata>, CommandError> {
    let xmp_path = sidecar_path(media_path);
    let size = match std::fs::symlink_metadata(&xmp_path) {
        Ok(meta) => meta.len(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(CommandError::io(format!("Failed to read XMP sidecar: {e}"))),
    };
    if size <= MAX_XMP_BYTES {
        if let Ok(content) = std::fs::read_to_string(&xmp_path) {
            let meta = parse_xmp(&content);
            if render_xmp(&meta) == content {
                return Ok(Some(meta));
            }
        }
    }
    Err(CommandError::invalid(format!(
        "{} may hold data from another app, so it was not changed",
        xmp_path
            .file_name()
            .unwrap_or(xmp_path.as_os_str())
            .to_string_lossy()
    )))
}

/// The location the sidecar gives `media_path`; `Some(None)` means it has none. Only a sidecar
/// VistoGallery wrote can say that, since another app's may simply not list it. For a video it
/// must say it was cleared: 0.7.x wrote video sidecars without reading the video's location.
pub(crate) fn sidecar_location(media_path: &Path) -> Option<Option<(f64, f64)>> {
    match read_xmp_sidecar(media_path).and_then(|meta| meta.latitude.zip(meta.longitude)) {
        Some(location) => Some(Some(location)),
        None => read_own_sidecar(media_path)
            .ok()
            .flatten()
            .filter(|meta| {
                meta.location_cleared
                    || !(meta.location_unstated || crate::media_dimensions::is_movie(media_path))
            })
            .map(|_| None),
    }
}

pub fn write_xmp_sidecar(media_path: &Path, meta: &XmpMetadata) -> Result<PathBuf, CommandError> {
    // shortcut: refuses sidecars other apps wrote, use an XML patcher when users need to edit those in place.
    read_own_sidecar(media_path)?;
    let xmp_path = sidecar_path(media_path);
    let parent = xmp_path
        .parent()
        .ok_or_else(|| CommandError::invalid("Media file has no parent folder for XMP sidecar"))?;
    if !parent.is_dir() {
        return Err(CommandError::not_found(format!(
            "Parent folder does not exist: {}",
            parent.display()
        )));
    }

    let xml = render_xmp(meta);
    let tmp_name = format!(
        ".{}.tmp.{}",
        xmp_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("sidecar.xmp"),
        uuid::Uuid::new_v4()
    );
    let tmp_path = parent.join(tmp_name);
    std::fs::write(&tmp_path, xml.as_bytes()).map_err(|e| {
        let _ = std::fs::remove_file(&tmp_path);
        CommandError::io(format!("Failed to write XMP sidecar: {e}"))
    })?;
    std::fs::rename(&tmp_path, &xmp_path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp_path);
        CommandError::io(format!("Failed to finalize XMP sidecar: {e}"))
    })?;
    Ok(xmp_path)
}

fn merge_keywords(existing: &[String], incoming: &[String], mode: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    match mode {
        "replace" => {
            for kw in incoming {
                let t = kw.trim();
                if !t.is_empty() && seen.insert(t.to_lowercase()) {
                    out.push(t.to_string());
                }
            }
        }
        "remove" => {
            let remove_set: HashSet<String> = incoming
                .iter()
                .map(|k| k.trim().to_lowercase())
                .filter(|k| !k.is_empty())
                .collect();
            for kw in existing {
                let t = kw.trim();
                if !t.is_empty()
                    && !remove_set.contains(&t.to_lowercase())
                    && seen.insert(t.to_lowercase())
                {
                    out.push(t.to_string());
                }
            }
        }
        _ => {
            for kw in existing.iter().chain(incoming.iter()) {
                let t = kw.trim();
                if !t.is_empty() && seen.insert(t.to_lowercase()) {
                    out.push(t.to_string());
                }
            }
        }
    }
    out
}

pub async fn run_batch_edit_metadata(
    db: &SqlitePool,
    req: &BatchMetadataRequest,
) -> Result<BatchMetadataResult, CommandError> {
    if req.item_ids.is_empty() {
        return Err(CommandError::invalid(
            "Select at least one item to update metadata",
        ));
    }

    let mode = req.keywords_mode.as_deref().unwrap_or("add");
    if !matches!(mode, "add" | "replace" | "remove") {
        return Err(CommandError::invalid(format!(
            "Unsupported keywords mode: {mode}"
        )));
    }

    let new_coords = match (req.clear_location, req.latitude, req.longitude) {
        (true, _, _) => Some(None),
        (false, Some(lat), Some(lon)) => {
            if !lat.is_finite() || !lon.is_finite() || lat.abs() > 90.0 || lon.abs() > 180.0 {
                return Err(CommandError::invalid(
                    "Latitude must be between -90 and 90, and longitude between -180 and 180",
                ));
            }
            if lat == 0.0 && lon == 0.0 {
                return Err(CommandError::invalid(
                    "Coordinates (0, 0) are treated as missing GPS fix",
                ));
            }
            Some(Some((lat, lon)))
        }
        (false, None, None) => None,
        _ => {
            return Err(CommandError::invalid("Provide both latitude and longitude"));
        }
    };

    let mut updated = 0usize;
    let mut sidecars_written = 0usize;
    let mut failed = Vec::new();
    let now = super::now_ms();

    type MediaMetadataRow = (
        String,
        Option<i64>,
        Option<String>,
        Option<f64>,
        Option<f64>,
    );

    for item_id in &req.item_ids {
        let row: Option<MediaMetadataRow> = sqlx::query_as(
            "SELECT path, captured_at, title, latitude, longitude FROM media_items WHERE id = ?",
        )
        .bind(item_id)
        .fetch_optional(db)
        .await?;

        let Some((path, cur_captured_at, cur_title, cur_lat, cur_lon)) = row else {
            failed.push(BatchMetadataFailure {
                item_id: item_id.clone(),
                path: String::new(),
                error: "Item not found in catalog".to_string(),
            });
            continue;
        };

        let existing_tags: Vec<String> = sqlx::query_scalar(
            "SELECT t.name FROM tags t JOIN media_tags mt ON mt.tag_id = t.id WHERE mt.media_id = ? ORDER BY t.name COLLATE NOCASE",
        )
        .bind(item_id)
        .fetch_all(db)
        .await?;

        let path_buf = PathBuf::from(&path);
        let read_path = path_buf.clone();
        let sidecar = match tokio::task::spawn_blocking(move || read_own_sidecar(&read_path))
            .await
            .map_err(|e| CommandError::internal(format!("XMP read task failed: {e}")))?
        {
            // A new sidecar may be shared with a file whose location this item knows nothing of.
            Ok(meta) => meta.unwrap_or_else(|| XmpMetadata {
                location_unstated: true,
                ..Default::default()
            }),
            Err(err) => {
                failed.push(BatchMetadataFailure {
                    item_id: item_id.clone(),
                    path,
                    error: err.message,
                });
                continue;
            }
        };

        let next_captured_at = req.captured_at.or(cur_captured_at);
        let new_title = req
            .title
            .as_deref()
            .map(|t| Some(t.trim().to_string()).filter(|t| !t.is_empty()));
        let next_title = new_title.clone().unwrap_or_else(|| cur_title.clone());
        let next_keywords = if !req.keywords.is_empty() || mode == "replace" {
            merge_keywords(&existing_tags, &req.keywords, mode)
        } else {
            existing_tags.clone()
        };
        let (next_lat, next_lon) = match new_coords {
            Some(coords) => coords.unzip(),
            None => (cur_lat, cur_lon),
        };

        // Files with the same stem share one sidecar, so fields this edit leaves alone keep the
        // sidecar's value there without changing this item's catalog row.
        let sidecar_keywords = merge_keywords(&sidecar.keywords, &existing_tags, "add");
        let sidecar_keywords = if !req.keywords.is_empty() || mode == "replace" {
            merge_keywords(&sidecar_keywords, &req.keywords, mode)
        } else {
            sidecar_keywords
        };
        let (sidecar_lat, sidecar_lon) = match (new_coords, sidecar.latitude.zip(sidecar.longitude))
        {
            (None, Some((lat, lon))) => (Some(lat), Some(lon)),
            _ => (next_lat, next_lon),
        };
        let location_cleared = sidecar_lat.zip(sidecar_lon).is_none()
            && (new_coords == Some(None) || sidecar.location_cleared);
        let xmp_meta = XmpMetadata {
            captured_at: req.captured_at.or(sidecar.captured_at).or(cur_captured_at),
            title: new_title.unwrap_or_else(|| sidecar.title.or(cur_title)),
            keywords: sidecar_keywords,
            latitude: sidecar_lat,
            longitude: sidecar_lon,
            location_cleared,
            location_unstated: sidecar.location_unstated
                && sidecar_lat.zip(sidecar_lon).is_none()
                && !location_cleared,
        };

        let write_res =
            tokio::task::spawn_blocking(move || write_xmp_sidecar(&path_buf, &xmp_meta))
                .await
                .map_err(|e| CommandError::internal(format!("XMP write task failed: {e}")))?;

        if let Err(err) = write_res {
            failed.push(BatchMetadataFailure {
                item_id: item_id.clone(),
                path,
                error: err.message,
            });
            continue;
        }
        sidecars_written += 1;

        sqlx::query(
            "UPDATE media_items SET captured_at = ?, title = ?, latitude = ?, longitude = ?, updated_at = ? WHERE id = ?",
        )
        .bind(next_captured_at)
        .bind(&next_title)
        .bind(next_lat)
        .bind(next_lon)
        .bind(now)
        .bind(item_id)
        .execute(db)
        .await?;

        if next_keywords != existing_tags {
            apply_item_tags(db, item_id, &next_keywords).await?;
        }
        updated += 1;
    }

    Ok(BatchMetadataResult {
        updated,
        sidecars_written,
        failed,
    })
}

#[tauri::command]
pub async fn batch_edit_metadata(
    request: BatchMetadataRequest,
    catalog: State<'_, crate::Catalog>,
) -> Result<BatchMetadataResult, CommandError> {
    let db = super::get_db(&catalog)?;
    run_batch_edit_metadata(&db, &request).await
}

#[cfg(test)]
mod tests;

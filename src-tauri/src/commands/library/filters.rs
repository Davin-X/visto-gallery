//! The WHERE clauses shared by every library query.

use super::*;

pub(super) fn push_library_filters(qb: &mut QueryBuilder<Sqlite>, f: &super::LibraryFilterDTO) {
    if let Some(kind) = &f.kind {
        qb.push(" AND kind = ").push_bind(kind.clone());
    }
    if let Some(favorite) = f.favorite {
        qb.push(" AND favorite = ")
            .push_bind(if favorite { 1i32 } else { 0i32 });
    }
    if let Some(hidden) = f.hidden {
        qb.push(" AND hidden = ")
            .push_bind(if hidden { 1i32 } else { 0i32 });
    }
    if let Some(animated) = f.animated {
        qb.push(" AND is_animated = ")
            .push_bind(if animated { 1i32 } else { 0i32 });
    }
    if let Some(album_id) = &f.album_id {
        qb.push(" AND id IN (SELECT media_id FROM album_items WHERE album_id = ")
            .push_bind(album_id.clone())
            .push(")");
    }
    if let Some(tags) = &f.tags {
        if !tags.is_empty() {
            // push_bind writes its own `?`, so the IN list is built from binds
            // only; writing literal placeholders as well produced `IN (?)) ?`.
            qb.push(
                " AND id IN (SELECT mt.media_id FROM media_tags mt JOIN tags t ON t.id = mt.tag_id WHERE t.name COLLATE NOCASE IN (",
            );
            let mut names = qb.separated(", ");
            for tag in tags {
                names.push_bind(tag.clone());
            }
            qb.push(")");
            if f.tag_match.as_deref() == Some("all") {
                // Tags are unique ignoring case (ASCII, like NOCASE), so
                // `Beach` and `beach` in one request count as one tag.
                let needed = tags
                    .iter()
                    .map(|tag| tag.to_ascii_lowercase())
                    .collect::<std::collections::HashSet<_>>()
                    .len() as i64;
                qb.push(" GROUP BY mt.media_id HAVING COUNT(DISTINCT lower(t.name)) = ")
                    .push_bind(needed);
            }
            qb.push(")");
        }
    }
    if let Some(size_min) = f.size_min {
        qb.push(" AND size >= ").push_bind(size_min);
    }
    if let Some(size_max) = f.size_max {
        qb.push(" AND size <= ").push_bind(size_max);
    }
    if let Some(extension) = &f.extension {
        // Normalise here, at the single choke point, so a direct
        // `LibraryFilterDTO { extension: Some(".JPG") }` caller still matches
        // the dot-less lowercase value stored in `media_items`.
        let extension = extension.trim().trim_start_matches('.').to_lowercase();
        if !extension.is_empty() {
            qb.push(" AND lower(extension) = ").push_bind(extension);
        }
    }
    if let Some(has_location) = f.has_location {
        qb.push(if has_location {
            " AND latitude IS NOT NULL AND longitude IS NOT NULL"
        } else {
            " AND (latitude IS NULL OR longitude IS NULL)"
        });
    }
    if let Some(orientation) = &f.orientation {
        match orientation.as_str() {
            "landscape" => {
                qb.push(" AND width IS NOT NULL AND height IS NOT NULL AND width > height");
            }
            "portrait" => {
                qb.push(" AND width IS NOT NULL AND height IS NOT NULL AND width < height");
            }
            "square" => {
                qb.push(" AND width IS NOT NULL AND height IS NOT NULL AND width = height AND width > 0");
            }
            _ => {}
        }
    }
    if let Some(query) = &f.query {
        // `%` and `_` typed by the user are literal characters, not wildcards.
        let like = format!("%{}%", escape_like(query));
        // A file picked on its own has no registered root, so only the name of
        // the folder it sits in is searchable: never the home-directory prefix.
        let sep = std::path::MAIN_SEPARATOR;
        let root = format!("rtrim(lf.path, '{sep}')");
        let under_root = format!("substr(media_items.path, 1, length({root})) = {root}");
        let dir = format!(
            "rtrim(rtrim(media_items.path, replace(media_items.path, '{sep}', '')), '{sep}')"
        );
        let loose_parent =
            format!("substr({dir}, length(rtrim({dir}, replace({dir}, '{sep}', ''))) + 1)");
        qb.push(" AND (name LIKE ")
            .push_bind(like.clone())
            .push(" ESCAPE '\\'")
            // Only the part of the path inside a registered library folder is
            // searchable. Matching the raw absolute path let a query like
            // `dev` hit the home-directory prefix and return the library.
            .push(format!(" OR EXISTS (SELECT 1 FROM library_folders lf WHERE {under_root}"))
            .push(format!(" AND substr(media_items.path, length({root}) + 2) LIKE "))
            .push_bind(like.clone())
            .push(" ESCAPE '\\')")
            .push(format!(" OR (NOT EXISTS (SELECT 1 FROM library_folders lf WHERE {under_root})"))
            .push(format!(" AND {loose_parent} LIKE "))
            .push_bind(like.clone())
            .push(" ESCAPE '\\')")
            .push(" OR extension LIKE ")
            .push_bind(like.clone())
            .push(" ESCAPE '\\' OR kind LIKE ")
            .push_bind(like.clone())
            .push(" ESCAPE '\\' OR COALESCE(camera, '') LIKE ")
            .push_bind(like.clone())
            .push(" ESCAPE '\\' OR COALESCE(lens, '') LIKE ")
            .push_bind(like.clone())
            .push(" ESCAPE '\\' OR EXISTS (SELECT 1 FROM media_tags mt JOIN tags t ON t.id = mt.tag_id WHERE mt.media_id = media_items.id AND t.name LIKE ")
            .push_bind(like.clone())
            .push(" ESCAPE '\\') OR EXISTS (SELECT 1 FROM media_search_index s WHERE s.media_id = media_items.id AND (s.text LIKE ")
            .push_bind(like.clone())
            .push(" ESCAPE '\\' OR s.labels LIKE ")
            .push_bind(like)
            .push(" ESCAPE '\\'))")
            .push(")");
    }
    if let Some(from) = f.date_from {
        qb.push(" AND COALESCE(captured_at, modified_at) >= ")
            .push_bind(from);
    }
    if let Some(to) = f.date_to {
        qb.push(" AND COALESCE(captured_at, modified_at) <= ")
            .push_bind(to);
    }
    if let Some(month) = &f.month {
        qb.push(" AND ")
            .push(TIMELINE_MONTH_SQL)
            .push(" = ")
            .push_bind(month.clone());
    }
    if let Some(source_path) = &f.source_path {
        let prefix = crate::commands::folder_prefix(source_path);
        qb.push(" AND (path = ")
            .push_bind(source_path.clone())
            .push(" OR substr(path, 1, length(")
            .push_bind(prefix.clone())
            .push(")) = ")
            .push_bind(prefix)
            .push(")");
    }
    if let Some(rating) = f.rating {
        qb.push(" AND rating >= ").push_bind(rating);
    }
    if let Some(color_label) = &f.color_label {
        qb.push(" AND color_label = ")
            .push_bind(color_label.clone());
    }
    if let Some(camera) = &f.camera {
        qb.push(" AND camera = ").push_bind(camera.clone());
    }
    if let Some(lens) = &f.lens {
        qb.push(" AND lens = ").push_bind(lens.clone());
    }
    let any = f.rule_match.as_deref() == Some("any");
    super::push_rules(qb, f.rules.as_deref().unwrap_or_default(), any);
}

//! The AND / OR / NOT rules of a Smart Album.

use crate::errors::CommandError;
use serde::{Deserialize, Serialize};
use sqlx::{QueryBuilder, Sqlite};
use ts_rs::TS;

const MAX_RULES: usize = 20;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[ts(optional_fields = nullable)]
pub struct SmartRule {
    #[ts(type = "\"source\" | \"size\" | \"duration\"")]
    pub field: String,
    /// NOT.
    #[serde(default)]
    pub negate: bool,
    /// Source folder, for `source` rules.
    pub path: Option<String>,
    /// Inclusive bounds: bytes for `size`, milliseconds for `duration`.
    pub min: Option<i64>,
    pub max: Option<i64>,
}

impl SmartRule {
    pub(crate) fn validate(rules: &[SmartRule]) -> Result<(), CommandError> {
        if rules.len() > MAX_RULES {
            return Err(CommandError::invalid(format!(
                "A Smart Album can have at most {MAX_RULES} rules"
            )));
        }
        for rule in rules {
            let valid = match rule.field.as_str() {
                "source" => rule.path.as_deref().is_some_and(|p| !p.trim().is_empty()),
                "size" | "duration" => {
                    (rule.min.is_some() || rule.max.is_some())
                        && rule.min.unwrap_or(0) >= 0
                        && rule.max.unwrap_or(i64::MAX) >= rule.min.unwrap_or(0)
                }
                _ => false,
            };
            if !valid {
                return Err(CommandError::invalid(format!(
                    "Incomplete or invalid Smart Album {} rule",
                    rule.field
                )));
            }
        }
        Ok(())
    }
}

/// Append `AND (rule OP rule …)`. Values are always bound.
pub(crate) fn push_rules(qb: &mut QueryBuilder<Sqlite>, rules: &[SmartRule], any: bool) {
    if rules.is_empty() {
        return;
    }
    qb.push(" AND (");
    for (index, rule) in rules.iter().enumerate() {
        if index > 0 {
            qb.push(if any { " OR " } else { " AND " });
        }
        let not = if rule.negate { "NOT " } else { "" };
        match rule.field.as_str() {
            "source" => {
                let path = rule.path.clone().unwrap_or_default();
                let prefix = crate::commands::folder_prefix(&path);
                qb.push(format!("{not}(path = "))
                    .push_bind(path)
                    .push(" OR substr(path, 1, length(")
                    .push_bind(prefix.clone())
                    .push(")) = ")
                    .push_bind(prefix)
                    .push(")");
            }
            "size" => {
                qb.push(format!("{not}(size BETWEEN "))
                    .push_bind(rule.min.unwrap_or(0))
                    .push(" AND ")
                    .push_bind(rule.max.unwrap_or(i64::MAX))
                    .push(")");
            }
            // Only videos with a known length have one, so NOT never pulls in
            // photos or unread files.
            "duration" => {
                qb.push(format!(
                    "(kind = 'video' AND COALESCE(duration_ms, 0) > 0 AND {not}(duration_ms BETWEEN "
                ))
                .push_bind(rule.min.unwrap_or(0))
                .push(" AND ")
                .push_bind(rule.max.unwrap_or(i64::MAX))
                .push("))");
            }
            // Validation rejects anything else; match nothing rather than all.
            _ => {
                qb.push("0");
            }
        }
    }
    qb.push(")");
}

#[cfg(test)]
mod tests {
    use crate::commands::{native, SmartAlbumFilter};

    #[tokio::test]
    async fn rules_combine_with_and_or_not() {
        let db = sqlx::SqlitePool::connect("sqlite::memory:").await.unwrap();
        sqlx::migrate!("./migrations").run(&db).await.unwrap();
        for (id, path, kind, size, duration) in [
            ("photo", "/a/p.jpg", "photo", 10, None),
            ("short", "/a/s.mp4", "video", 10, Some(5_000)),
            ("long", "/b/l.mp4", "video", 900, Some(90_000)),
            ("unknown", "/b/u.mkv", "video", 10, Some(0)),
        ] {
            sqlx::query("INSERT INTO media_items (id, path, name, extension, kind, size, modified_at, created_at, updated_at, duration_ms) VALUES (?, ?, 'n', 'x', ?, ?, 1, 1, 1, ?)")
                .bind(id).bind(native(path)).bind(kind).bind(size).bind(duration)
                .execute(&db).await.unwrap();
        }
        let ids = |rules: serde_json::Value, rule_match: &str| {
            let filter: SmartAlbumFilter = serde_json::from_value(
                serde_json::json!({"rules": rules, "ruleMatch": rule_match}),
            )
            .unwrap();
            filter.validate().unwrap();
            let db = db.clone();
            async move {
                let page = crate::commands::library::get_library_items_page(
                    &db,
                    filter.to_library_filter(),
                )
                .await
                .unwrap();
                let mut ids: Vec<String> = page.items.into_iter().map(|item| item.id).collect();
                ids.sort();
                ids
            }
        };
        let not_long = serde_json::json!([{"field": "duration", "negate": true, "min": 60_000}]);
        assert_eq!(ids(not_long, "all").await, ["short"]);
        let either = serde_json::json!([
            {"field": "source", "path": native("/a")},
            {"field": "size", "min": 500}
        ]);
        assert_eq!(ids(either.clone(), "any").await, ["long", "photo", "short"]);
        assert!(ids(either, "all").await.is_empty());
        let outside =
            serde_json::json!([{"field": "source", "negate": true, "path": native("/a/")}]);
        assert_eq!(ids(outside, "all").await, ["long", "unknown"]);

        // Rewriting a file invalidates its stored length.
        sqlx::query("UPDATE media_items SET size = 11 WHERE id = 'short'")
            .execute(&db)
            .await
            .unwrap();
        let left: Option<i64> =
            sqlx::query_scalar("SELECT duration_ms FROM media_items WHERE id = 'short'")
                .fetch_one(&db)
                .await
                .unwrap();
        assert_eq!(left, None);
    }

    #[test]
    fn old_stored_filters_still_load() {
        let filter: SmartAlbumFilter = serde_json::from_str(r#"{"sizeMin":1}"#).unwrap();
        assert_eq!(filter.rules, None);
        assert!(!serde_json::to_string(&filter).unwrap().contains("rule"));
    }
}

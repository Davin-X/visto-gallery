//! Column-checked table copies used by restore.

use super::*;

/// Copies one table between the two attached databases, keeping only the
/// columns the backup actually carries. Backups written by older builds may
/// lack columns this build has (e.g. hidden_reason before 2026-11); restore
/// what is present rather than fail the whole restore.
pub(super) async fn copy_table(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    table: &str,
    columns: &[&str],
) -> Result<(), CommandError> {
    // The schema argument selects *which* database's table to describe. A
    // schema prefix on the pragma function itself (`restore_src.pragma_table_info`)
    // is ignored and would describe the main catalog instead, so a backup
    // missing a column would silently look complete.
    let present: std::collections::HashSet<String> =
        sqlx::query_scalar::<_, String>("SELECT name FROM pragma_table_info(?, 'restore_src')")
            .bind(table)
            .fetch_all(&mut **tx)
            .await
            .map_err(|e| CommandError::database(format!("Could not read {table}'s schema: {e}")))?
            .into_iter()
            .collect();
    let kept: Vec<String> = columns
        .iter()
        .filter(|column| present.contains(**column))
        .map(|column| column.to_string())
        .collect();
    if kept.is_empty() {
        return Ok(());
    }
    let quoted_table = quote_ident(table);
    let columns = kept
        .iter()
        .map(|column| quote_ident(column))
        .collect::<Vec<_>>()
        .join(", ");
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "INSERT INTO {quoted_table} ({columns}) SELECT {columns} FROM restore_src.{quoted_table}"
    )))
    .execute(&mut **tx)
    .await
    .map_err(|e| CommandError::database(format!("Could not restore {table}: {e}")))?;
    Ok(())
}

pub(super) async fn table_exists(
    conn: &mut SqliteConnection,
    schema: &str,
    table: &str,
) -> Result<bool, CommandError> {
    let sql = format!(
        "SELECT 1 FROM {}.sqlite_master WHERE type = 'table' AND name = ? LIMIT 1",
        quote_ident(schema)
    );
    let found: Option<i64> = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(table)
        .fetch_optional(&mut *conn)
        .await?;
    Ok(found.is_some())
}

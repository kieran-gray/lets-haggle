use anyhow::{Context, Result};
use serde::Deserialize;
use worker::{SqlStorage, SqlStorageValue};

#[derive(Deserialize)]
struct SchemaVersion {
    version: i64,
}

pub fn ensure_schema(
    sql: &SqlStorage,
    version: i64,
    migrate: impl FnOnce() -> Result<()>,
) -> Result<()> {
    sql.exec(
        "CREATE TABLE IF NOT EXISTS schema_metadata (
            id INTEGER PRIMARY KEY CHECK (id = 0),
            version INTEGER NOT NULL
        )",
        None,
    )
    .context("Failed to ensure schema_metadata table")?;

    let current = sql
        .exec("SELECT version FROM schema_metadata WHERE id = 0", None)
        .context("Failed to read schema version")?
        .to_array::<SchemaVersion>()
        .context("Failed to parse schema version")?
        .first()
        .map(|row| row.version)
        .unwrap_or(0);

    if current >= version {
        return Ok(());
    }

    migrate()?;

    sql.exec(
        "INSERT INTO schema_metadata (id, version) VALUES (0, ?1)
         ON CONFLICT(id) DO UPDATE SET version = ?1",
        Some(vec![SqlStorageValue::Integer(version)]),
    )
    .context("Failed to record schema version")?;

    Ok(())
}

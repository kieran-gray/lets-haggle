use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Deserialize)]
pub struct PaginatedQuery {
    pub limit: Option<usize>,
    pub cursor: Option<String>,
}

#[derive(Clone, Debug)]
pub struct DecodedCursor {
    pub last_updated_at: DateTime<Utc>,
    pub last_id: String,
}

pub trait Cursor {
    fn id(&self) -> String;
    fn updated_at(&self) -> DateTime<Utc>;
}

#[derive(Serialize)]
pub struct PaginatedResponse<T> {
    pub data: Vec<T>,
    pub next_cursor: Option<String>,
    pub has_more: bool,
}

pub fn encode_cursor(item: &impl Cursor) -> String {
    format!("{}|{}", item.updated_at().to_rfc3339(), item.id())
}

pub fn decode_cursor(cursor: &str) -> Result<DecodedCursor> {
    let (ts, id) = cursor.split_once('|').context("malformed cursor")?;
    Ok(DecodedCursor {
        last_updated_at: DateTime::parse_from_rfc3339(ts)
            .context("malformed cursor timestamp")?
            .with_timezone(&Utc),
        last_id: id.to_string(),
    })
}

pub fn paginate<R, T, F>(mut rows: Vec<R>, limit: usize, map: F) -> Result<PaginatedResponse<T>>
where
    R: Cursor,
    F: Fn(R) -> Result<T>,
{
    let has_more = rows.len() > limit;
    rows.truncate(limit);
    let next_cursor = if has_more {
        rows.last().map(|r| encode_cursor(r))
    } else {
        None
    };
    let data = rows.into_iter().map(map).collect::<Result<Vec<T>>>()?;
    Ok(PaginatedResponse {
        data,
        next_cursor,
        has_more,
    })
}

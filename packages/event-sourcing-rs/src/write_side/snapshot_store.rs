use anyhow::Result;

#[derive(Debug, Clone)]
pub struct SnapshotRow {
    pub version: i64,
    pub state: String,
}

pub trait SnapshotStoreTrait {
    fn init_schema(&self) -> Result<()>;
    fn load(&self, aggregate_type: &str, aggregate_id: &str) -> Result<Option<SnapshotRow>>;
    fn save(
        &self,
        aggregate_type: &str,
        aggregate_id: &str,
        version: i64,
        state: &str,
    ) -> Result<()>;
    fn delete(&self, aggregate_type: &str, aggregate_id: &str) -> Result<()>;
}

use anyhow::{Context, Result};
use lets_haggle_cloud_core::{HaggleSessionSummary, OwnerInboxRow, OwnerInboxView};
use lets_haggle_event_sourcing_rs::{EventEnvelope, SyncProjector};
use serde::Deserialize;
use worker::SqlStorage;

use crate::organisation::{
    domain_event::DomainEvent, write_side::domain::session_request::SessionRequestEvent,
};

#[derive(Debug, Deserialize)]
struct OwnerHaggleRow {
    session_id: String,
    offer_id: String,
    offer_name: String,
    customer_contact_display: String,
    contact_address_status: String,
    lifecycle: String,
    turn: Option<String>,
    proposal_version: i64,
    total: i64,
    currency: String,
    session_version: i64,
    initialized: i64,
    last_activity_at: String,
}

impl OwnerHaggleRow {
    fn into_view(self) -> Result<OwnerInboxRow> {
        Ok(OwnerInboxRow {
            session_id: self.session_id,
            offer_id: self.offer_id,
            offer_name: self.offer_name,
            customer_contact_display: self.customer_contact_display,
            contact_address_status: self.contact_address_status,
            lifecycle: serde_json::from_str(&self.lifecycle).context("Invalid haggle lifecycle")?,
            turn: self
                .turn
                .map(|value| serde_json::from_str(&value))
                .transpose()
                .context("Invalid haggle turn")?,
            proposal_version: u64::try_from(self.proposal_version)
                .context("Invalid proposal version")?,
            total: self.total,
            currency: self.currency,
            session_version: u64::try_from(self.session_version)
                .context("Invalid session version")?,
            initialized: self.initialized != 0,
            last_activity_at: self.last_activity_at,
        })
    }
}

pub trait OwnerHagglesRepositoryTrait {
    fn list_for_owner(&self, owner_user_id: &str) -> Result<OwnerInboxView>;
    fn insert_request(
        &self,
        initialization: &lets_haggle_cloud_core::SessionInitialization,
    ) -> Result<()>;
    fn mark_initialized(&self, session_id: &str, session_version: u64) -> Result<()>;
    fn record_summary(&self, summary: &HaggleSessionSummary) -> Result<()>;
}

pub struct SqlOwnerHagglesRepository {
    sql: SqlStorage,
}

impl SqlOwnerHagglesRepository {
    pub fn create(sql: SqlStorage) -> Self {
        Self { sql }
    }

    pub fn init_schema(&self) -> Result<()> {
        self.sql
            .exec(
                "CREATE TABLE IF NOT EXISTS owner_haggles (
                    session_id TEXT PRIMARY KEY,
                    organisation_id TEXT NOT NULL,
                    owner_user_id TEXT NOT NULL,
                    offer_id TEXT NOT NULL,
                    offer_name TEXT NOT NULL,
                    customer_contact_display TEXT NOT NULL,
                    contact_address_status TEXT NOT NULL,
                    lifecycle TEXT NOT NULL,
                    turn TEXT,
                    proposal_version INTEGER NOT NULL,
                    total INTEGER NOT NULL,
                    currency TEXT NOT NULL,
                    session_version INTEGER NOT NULL,
                    initialized INTEGER NOT NULL,
                    last_activity_at TEXT NOT NULL
                )",
                None,
            )
            .context("Could not create owner haggle inbox")?;
        self.sql
            .exec(
                "CREATE INDEX IF NOT EXISTS idx_owner_haggles_owner_activity
                 ON owner_haggles(owner_user_id, last_activity_at)",
                None,
            )
            .context("Could not create owner haggle inbox index")?;
        Ok(())
    }
}

impl OwnerHagglesRepositoryTrait for SqlOwnerHagglesRepository {
    fn list_for_owner(&self, owner_user_id: &str) -> Result<OwnerInboxView> {
        let rows = self
            .sql
            .exec(
                "SELECT session_id, offer_id, offer_name, customer_contact_display,
                        contact_address_status, lifecycle, turn, proposal_version,
                        total, currency, session_version, initialized, last_activity_at
                 FROM owner_haggles WHERE owner_user_id = ?1
                 ORDER BY last_activity_at DESC",
                Some(vec![owner_user_id.into()]),
            )
            .context("Could not read owner haggle inbox")?
            .to_array::<OwnerHaggleRow>()
            .context("Could not parse owner haggle inbox")?;
        Ok(OwnerInboxView {
            rows: rows
                .into_iter()
                .map(OwnerHaggleRow::into_view)
                .collect::<Result<Vec<_>>>()?,
        })
    }

    fn insert_request(
        &self,
        initialization: &lets_haggle_cloud_core::SessionInitialization,
    ) -> Result<()> {
        self.sql
            .exec(
                "INSERT OR IGNORE INTO owner_haggles (
                    session_id, organisation_id, owner_user_id, offer_id, offer_name,
                    customer_contact_display, contact_address_status, lifecycle, turn,
                    proposal_version, total, currency, session_version, initialized,
                    last_activity_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'unverified', ?7, ?8, 1, ?9, ?10, 0, 0, ?11)",
                Some(vec![
                    initialization.session_id.clone().into(),
                    initialization.organisation_id.clone().into(),
                    initialization.owner_user_id.clone().into(),
                    initialization.offer_id.clone().into(),
                    initialization.public_offer.name.clone().into(),
                    initialization.customer_contact_display.clone().into(),
                    serde_json::to_string(&lets_haggle_cloud_core::HaggleLifecycle::Active)?.into(),
                    serde_json::to_string(&lets_haggle_cloud_core::ParticipantRole::Customer)?
                        .into(),
                    initialization.public_offer.baseline_total.into(),
                    initialization.public_offer.currency.clone().into(),
                    initialization.requested_at.clone().into(),
                ]),
            )
            .context("Could not add owner haggle inbox row")?;
        Ok(())
    }

    fn mark_initialized(&self, session_id: &str, session_version: u64) -> Result<()> {
        self.sql
            .exec(
                "UPDATE owner_haggles SET initialized = 1, session_version = MAX(session_version, ?2)
                 WHERE session_id = ?1",
                Some(vec![session_id.into(), i64::try_from(session_version)?.into()]),
            )
            .context("Could not mark owner haggle initialized")?;
        Ok(())
    }

    fn record_summary(&self, summary: &HaggleSessionSummary) -> Result<()> {
        self.sql
            .exec(
                "UPDATE owner_haggles SET lifecycle = ?2, turn = ?3, proposal_version = ?4,
                        total = ?5, currency = ?6, session_version = ?7,
                        initialized = 1, last_activity_at = ?8
                 WHERE session_id = ?1 AND session_version < ?7",
                Some(vec![
                    summary.session_id.clone().into(),
                    serde_json::to_string(&summary.lifecycle)?.into(),
                    summary
                        .turn
                        .map(|turn| serde_json::to_string(&turn))
                        .transpose()?
                        .into(),
                    i64::try_from(summary.proposal_version)?.into(),
                    summary.total.into(),
                    summary.currency.clone().into(),
                    i64::try_from(summary.session_version)?.into(),
                    summary.last_activity_at.clone().into(),
                ]),
            )
            .context("Could not update owner haggle inbox row")?;
        Ok(())
    }
}

pub struct OwnerHagglesProjector {
    repository: Box<dyn OwnerHagglesRepositoryTrait>,
}

impl OwnerHagglesProjector {
    pub fn create(repository: Box<dyn OwnerHagglesRepositoryTrait>) -> Self {
        Self { repository }
    }
}

impl SyncProjector<DomainEvent> for OwnerHagglesProjector {
    fn name(&self) -> &str {
        "OwnerHagglesProjector"
    }

    fn project_batch(&self, events: &[EventEnvelope<DomainEvent>]) -> Result<()> {
        for envelope in events {
            let DomainEvent::SessionRequest(event) = &envelope.event else {
                continue;
            };
            match event {
                SessionRequestEvent::SessionRequested(event) => {
                    self.repository.insert_request(&event.initialization)?;
                }
                SessionRequestEvent::SessionInitializationConfirmed(event) => {
                    self.repository
                        .mark_initialized(&event.session_id, event.session_version)?;
                }
                SessionRequestEvent::SessionSummaryRecorded(event) => {
                    self.repository.record_summary(&event.summary)?;
                }
            }
        }
        Ok(())
    }
}

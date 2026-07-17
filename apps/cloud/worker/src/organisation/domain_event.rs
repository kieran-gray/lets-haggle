use anyhow::{Context, Result, bail};
use chrono::NaiveDateTime;
use lets_haggle_event_sourcing_rs::{EventEnvelope, EventMetadata, EventRowDecode, StoredEventRow};
use serde::{Deserialize, Serialize};

use crate::organisation::write_side::domain::{
    offer::OfferEvent, session_request::SessionRequestEvent, stripe_catalog::StripeCatalogEvent,
    stripe_connection::StripeConnectionEvent,
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "aggregate", content = "event")]
pub enum DomainEvent {
    Offer(OfferEvent),
    SessionRequest(SessionRequestEvent),
    StripeCatalog(StripeCatalogEvent),
    StripeConnection(StripeConnectionEvent),
}

impl EventRowDecode for DomainEvent {
    fn envelope_from_row(row: &StoredEventRow) -> Result<EventEnvelope<Self>> {
        let event = match row.aggregate_type.as_str() {
            "offer" => DomainEvent::Offer(
                serde_json::from_str(&row.event_data)
                    .context("Could not deserialize offer event")?,
            ),
            "session_request" => DomainEvent::SessionRequest(
                serde_json::from_str(&row.event_data)
                    .context("Could not deserialize session request event")?,
            ),
            "stripe_connection" => DomainEvent::StripeConnection(
                serde_json::from_str(&row.event_data)
                    .context("Could not deserialize Stripe connection event")?,
            ),
            "stripe_catalog" => DomainEvent::StripeCatalog(
                serde_json::from_str(&row.event_data)
                    .context("Could not deserialize Stripe catalog event")?,
            ),
            other => bail!("Unknown aggregate type: {other}"),
        };
        let timestamp = NaiveDateTime::parse_from_str(&row.created_at, "%Y-%m-%d %H:%M:%S")
            .context("Could not parse event timestamp")?
            .and_utc();
        Ok(EventEnvelope {
            metadata: EventMetadata {
                aggregate_id: row.aggregate_id.clone(),
                sequence: row.sequence,
                event_version: row.event_version,
                timestamp,
                user_id: row.user_id.clone(),
            },
            event,
        })
    }
}

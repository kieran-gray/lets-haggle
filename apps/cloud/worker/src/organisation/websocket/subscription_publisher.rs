use std::{
    collections::{BTreeMap, btree_map::Entry},
    rc::Rc,
};

use anyhow::{Context, Result};
use lets_haggle_cloud_core::{ApiQuery, RealtimeServerMessage, ValidatedSubscription};
use lets_haggle_event_sourcing_rs::{EventRowDecode, EventStoreTrait, StoredEventRow};
use lets_haggle_workers_shared::User;
use tracing::warn;
use worker::WebSocket;

use crate::organisation::{
    domain_event::DomainEvent,
    read_side::query_handler::QueryHandler,
    setup::state::ReadModel,
    websocket::{change_set::ReadModelChangeSet, middleware::extract_attachment_from_websocket},
};

pub struct SubscriptionEventReader {
    event_store: Rc<dyn EventStoreTrait>,
    default_batch_size: i64,
}

impl SubscriptionEventReader {
    pub fn new(event_store: Rc<dyn EventStoreTrait>, default_batch_size: i64) -> Self {
        Self {
            event_store,
            default_batch_size,
        }
    }

    pub fn events_in_range(
        &self,
        since_sequence: i64,
        through_sequence: i64,
    ) -> Result<Vec<StoredEventRow>> {
        self.event_store
            .events_since(since_sequence, self.default_batch_size)
            .map(|events| {
                events
                    .into_iter()
                    .take_while(|event| event.sequence <= through_sequence)
                    .collect()
            })
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct SubscriptionFingerprint {
    query: String,
    user_id: String,
}

struct Subscriber<R> {
    recipient: R,
    subscription_id: String,
}

struct SubscriptionCandidate<R> {
    recipient: R,
    subscription_id: String,
    user: User,
    subscription: ValidatedSubscription,
}

struct SubscriptionGroup<R> {
    query: ApiQuery,
    execution_user: User,
    subscribers: Vec<Subscriber<R>>,
}

pub fn publish_subscriptions(
    websockets: &[WebSocket],
    events: &[StoredEventRow],
    sequence: i64,
    read_model: &ReadModel,
) -> Result<()> {
    let mut changes = ReadModelChangeSet::default();
    for row in events {
        changes.record(&DomainEvent::envelope_from_row(row)?.event);
    }
    let mut candidates = Vec::new();
    for websocket in websockets {
        let attachment = match extract_attachment_from_websocket(websocket) {
            Ok(attachment) => attachment,
            Err(error) => {
                warn!(error = %error, "Skipped WebSocket with invalid realtime state");
                continue;
            }
        };
        for (subscription_id, subscription) in attachment.subscriptions {
            candidates.push(SubscriptionCandidate {
                recipient: websocket.clone(),
                subscription_id,
                user: attachment.user.clone(),
                subscription,
            });
        }
    }
    let groups = group_subscriptions(candidates, &changes)?;
    let handler = QueryHandler::new(read_model);
    for group in groups.into_values() {
        match handler.handle(group.query, &group.execution_user) {
            Ok(data) => {
                for subscriber in group.subscribers {
                    send_message(
                        &subscriber.recipient,
                        &RealtimeServerMessage::Snapshot {
                            subscription_id: subscriber.subscription_id,
                            seq: sequence,
                            data: data.clone(),
                        },
                    );
                }
            }
            Err(error) => {
                warn!(error = %error, "Could not refresh realtime subscription");
                for subscriber in group.subscribers {
                    send_message(
                        &subscriber.recipient,
                        &RealtimeServerMessage::SubscriptionError {
                            subscription_id: subscriber.subscription_id,
                            code: "refresh_failed".to_string(),
                        },
                    );
                }
            }
        }
    }
    Ok(())
}

fn group_subscriptions<R>(
    candidates: Vec<SubscriptionCandidate<R>>,
    changes: &ReadModelChangeSet,
) -> Result<BTreeMap<SubscriptionFingerprint, SubscriptionGroup<R>>> {
    let mut groups = BTreeMap::new();
    for candidate in candidates {
        if !changes.affects(&candidate.subscription.query) {
            continue;
        }
        let fingerprint = SubscriptionFingerprint {
            query: serde_json::to_string(&candidate.subscription.query)
                .context("Could not fingerprint realtime query")?,
            user_id: candidate.user.user_id.clone(),
        };
        let subscriber = Subscriber {
            recipient: candidate.recipient,
            subscription_id: candidate.subscription_id,
        };
        match groups.entry(fingerprint) {
            Entry::Vacant(entry) => {
                entry.insert(SubscriptionGroup {
                    query: candidate.subscription.query,
                    execution_user: candidate.user,
                    subscribers: vec![subscriber],
                });
            }
            Entry::Occupied(mut entry) => entry.get_mut().subscribers.push(subscriber),
        }
    }
    Ok(groups)
}

fn send_message(websocket: &WebSocket, message: &RealtimeServerMessage) {
    let payload = match serde_json::to_string(message) {
        Ok(payload) => payload,
        Err(error) => {
            warn!(error = %error, "Could not serialize realtime message");
            return;
        }
    };
    if let Err(error) = websocket.send_with_str(payload) {
        warn!(error = ?error, "Could not send realtime message");
    }
}

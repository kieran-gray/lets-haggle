use std::{collections::BTreeMap, result::Result as StdResult};

use lets_haggle_cloud_core::{
    ApiQuery, DoTarget, RealtimeClientMessage,
    limits::{
        MAX_REALTIME_ATTACHMENT_BYTES, MAX_REALTIME_QUERY_BYTES,
        MAX_REALTIME_SUBSCRIPTION_ID_BYTES, MAX_REALTIME_SUBSCRIPTIONS,
    },
};
pub use lets_haggle_cloud_core::{SubscriptionDelivery, ValidatedSubscription};
use lets_haggle_workers_shared::User;
use serde::{Deserialize, Serialize};
use tracing::error;
use worker::{Result, WebSocketIncomingMessage};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebSocketAttachment {
    pub user: User,
    pub scope_id: String,
    pub subscriptions: BTreeMap<String, ValidatedSubscription>,
}

impl WebSocketAttachment {
    pub fn new(user: User, scope_id: String) -> Self {
        Self {
            user,
            scope_id,
            subscriptions: BTreeMap::new(),
        }
    }

    pub fn validate_subscription(
        &self,
        subscription_id: &str,
        query: &ApiQuery,
    ) -> StdResult<ValidatedSubscription, String> {
        if subscription_id.is_empty() || subscription_id.len() > MAX_REALTIME_SUBSCRIPTION_ID_BYTES
        {
            return Err("Invalid subscription id".to_string());
        }
        if !self.subscriptions.contains_key(subscription_id)
            && self.subscriptions.len() >= MAX_REALTIME_SUBSCRIPTIONS
        {
            return Err("Subscription limit reached".to_string());
        }
        if serde_json::to_vec(query)
            .map_err(|e| format!("Failed to serialize query: {e}"))?
            .len()
            > MAX_REALTIME_QUERY_BYTES
        {
            return Err("Subscription query is too large".to_string());
        }

        let caller_org = self
            .user
            .organisation_id
            .as_deref()
            .ok_or_else(|| "No active organisation".to_string())?;
        if query.organisation_id() != caller_org {
            return Err("Organisation does not match the authenticated caller".to_string());
        }
        if query.do_target() != DoTarget::Org || query.routing_key() != self.scope_id {
            return Err("Query does not belong to this organisation".to_string());
        }

        let subscription = ValidatedSubscription {
            query: query.clone(),
            delivery: SubscriptionDelivery::Snapshot,
        };
        let mut candidate = self.clone();
        candidate
            .subscriptions
            .insert(subscription_id.to_string(), subscription.clone());
        if serde_json::to_vec(&candidate)
            .map_err(|e| format!("Failed to serialize subscription state: {e}"))?
            .len()
            > MAX_REALTIME_ATTACHMENT_BYTES
        {
            return Err("Subscription state is too large".to_string());
        }

        Ok(subscription)
    }
}

pub fn parse_websocket_message(message: WebSocketIncomingMessage) -> Result<RealtimeClientMessage> {
    match message {
        WebSocketIncomingMessage::String(data) => serde_json::from_str(&data).map_err(|e| {
            error!(error = ?e, message = %data, "Failed to parse realtime request");
            worker::Error::RustError(format!("Failed to parse realtime request: {e}"))
        }),
        WebSocketIncomingMessage::Binary(data) => serde_json::from_slice(&data).map_err(|e| {
            error!(error = ?e, "Failed to parse realtime request");
            worker::Error::RustError(format!("Failed to parse realtime request: {e}"))
        }),
    }
}

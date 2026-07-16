use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::ApiQuery;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SubscriptionDelivery {
    Snapshot,
    Stale,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValidatedSubscription {
    pub query: ApiQuery,
    pub delivery: SubscriptionDelivery,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind")]
pub enum RealtimeRequest {
    Ping,
    Subscribe {
        subscription_id: String,
        #[serde(flatten)]
        query: ApiQuery,
    },
    Unsubscribe {
        subscription_id: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RealtimeClientMessage {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
    #[serde(flatten)]
    pub request: RealtimeRequest,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "kind")]
pub enum RealtimeServerMessage {
    Snapshot {
        subscription_id: String,
        seq: i64,
        data: Value,
    },
    Stale {
        subscription_id: String,
        seq: i64,
    },
    SubscriptionError {
        subscription_id: String,
        code: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct RealtimeResponse {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub correlation_id: Option<String>,
    pub success: bool,
    pub data: Option<Value>,
    pub error: Option<String>,
}

impl RealtimeResponse {
    pub fn success(correlation_id: Option<String>, data: Option<Value>) -> Self {
        Self {
            correlation_id,
            success: true,
            data,
            error: None,
        }
    }

    pub fn error(correlation_id: Option<String>, error: impl Into<String>) -> Self {
        Self {
            correlation_id,
            success: false,
            data: None,
            error: Some(error.into()),
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn subscribe_flattens_the_api_query_envelope() {
        let message: RealtimeClientMessage = serde_json::from_value(json!({
            "correlation_id": "req_123",
            "kind": "Subscribe",
            "subscription_id": "offer-detail",
            "type": "Offer",
            "payload": {
                "type": "GetOffer",
                "payload": {
                    "organisation_id": "org_123",
                    "offer_id": "offer_123"
                }
            }
        }))
        .unwrap();

        let RealtimeRequest::Subscribe {
            subscription_id,
            query,
        } = message.request
        else {
            panic!("expected subscribe request");
        };

        assert_eq!(subscription_id, "offer-detail");
        assert_eq!(query.organisation_id(), "org_123");
        assert_eq!(query.routing_key(), "org_123");
    }

    #[test]
    fn snapshot_uses_the_unsolicited_server_shape() {
        let message = RealtimeServerMessage::Snapshot {
            subscription_id: "connector-detail".to_string(),
            seq: 42,
            data: json!({ "connector_id": "connector_123" }),
        };

        assert_eq!(
            serde_json::to_value(message).unwrap(),
            json!({
                "kind": "Snapshot",
                "subscription_id": "connector-detail",
                "seq": 42,
                "data": { "connector_id": "connector_123" }
            })
        );
    }
}

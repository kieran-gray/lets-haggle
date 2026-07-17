use lets_haggle_cloud_core::StripeEnvironment;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum StripeConnectionCommand {
    Initiate {
        stripe_connection_id: Uuid,
        organisation_id: String,
        environment: StripeEnvironment,
    },
    Activate {
        stripe_connection_id: Uuid,
        organisation_id: String,
        environment: StripeEnvironment,
        provider_config_key: String,
        nango_connection_id: String,
        stripe_account_id: String,
        display_name: String,
    },
    Fail {
        stripe_connection_id: Uuid,
        organisation_id: String,
        error_code: String,
    },
    Disconnect {
        stripe_connection_id: Uuid,
        organisation_id: String,
    },
}

impl StripeConnectionCommand {
    pub fn aggregate_id(&self) -> Uuid {
        match self {
            Self::Initiate {
                stripe_connection_id,
                ..
            }
            | Self::Activate {
                stripe_connection_id,
                ..
            }
            | Self::Fail {
                stripe_connection_id,
                ..
            }
            | Self::Disconnect {
                stripe_connection_id,
                ..
            } => *stripe_connection_id,
        }
    }
}

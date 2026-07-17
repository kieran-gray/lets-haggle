use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::{routing::DoTarget, value_objects::stripe_connection::StripeEnvironment};

const STRIPE_CONNECTION_NAMESPACE: Uuid =
    Uuid::from_u128(0x7b63_337f_538e_47c8_9a44_0745_a4c4_d09d);

pub fn stripe_connection_aggregate_id(
    organisation_id: &str,
    environment: StripeEnvironment,
) -> Uuid {
    Uuid::new_v5(
        &STRIPE_CONNECTION_NAMESPACE,
        format!("{organisation_id}:{}", environment.as_str()).as_bytes(),
    )
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
pub enum StripeConnectionCommand {
    InitiateStripeConnection {
        organisation_id: String,
        environment: StripeEnvironment,
    },
    ActivateStripeConnection {
        organisation_id: String,
        stripe_connection_id: Uuid,
        environment: StripeEnvironment,
        provider_config_key: String,
        nango_connection_id: String,
        stripe_account_id: String,
        display_name: String,
    },
    FailStripeConnection {
        organisation_id: String,
        stripe_connection_id: Uuid,
        error_code: String,
    },
    DisconnectStripeConnection {
        organisation_id: String,
        stripe_connection_id: Uuid,
    },
}

impl StripeConnectionCommand {
    pub fn organisation_id(&self) -> String {
        match self {
            Self::InitiateStripeConnection {
                organisation_id, ..
            }
            | Self::ActivateStripeConnection {
                organisation_id, ..
            }
            | Self::FailStripeConnection {
                organisation_id, ..
            }
            | Self::DisconnectStripeConnection {
                organisation_id, ..
            } => organisation_id.clone(),
        }
    }

    pub fn routing_key(&self) -> String {
        self.organisation_id()
    }

    pub fn do_target(&self) -> DoTarget {
        DoTarget::Org
    }

    pub fn aggregate_id(&self) -> Uuid {
        match self {
            Self::InitiateStripeConnection {
                organisation_id,
                environment,
            } => stripe_connection_aggregate_id(organisation_id, *environment),
            Self::ActivateStripeConnection {
                stripe_connection_id,
                ..
            }
            | Self::FailStripeConnection {
                stripe_connection_id,
                ..
            }
            | Self::DisconnectStripeConnection {
                stripe_connection_id,
                ..
            } => *stripe_connection_id,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StripeConnectionCommandResult {
    pub stripe_connection_id: Uuid,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connection_ids_are_stable_per_organisation_and_environment() {
        let sandbox = stripe_connection_aggregate_id("org", StripeEnvironment::Sandbox);
        assert_eq!(
            sandbox,
            stripe_connection_aggregate_id("org", StripeEnvironment::Sandbox)
        );
        assert_ne!(
            sandbox,
            stripe_connection_aggregate_id("org", StripeEnvironment::Live)
        );
        assert_ne!(
            sandbox,
            stripe_connection_aggregate_id("other", StripeEnvironment::Sandbox)
        );
    }

    #[test]
    fn stripe_connections_route_to_the_organisation() {
        let command = StripeConnectionCommand::InitiateStripeConnection {
            organisation_id: "org".into(),
            environment: StripeEnvironment::Sandbox,
        };
        assert_eq!(command.routing_key(), "org");
        assert_eq!(command.do_target(), DoTarget::Org);
    }
}

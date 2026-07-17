use std::rc::Rc;

use lets_haggle_cloud_core::{
    StripeConnectionCommand as StripeConnectionApiCommand, StripeConnectionCommandResult,
    stripe_connection_aggregate_id,
};
use lets_haggle_event_sourcing_rs::{Aggregate, AggregateRepositoryTrait, apply_events};
use lets_haggle_workers_shared::User;

use crate::organisation::{
    authorization::{Action, Authorizer, Principal, resolve_principal},
    exceptions::AppError,
    write_side::domain::stripe_connection::{StripeConnection, StripeConnectionCommand},
};

#[derive(Clone)]
pub struct StripeConnectionCommandProcessor {
    repository: Rc<dyn AggregateRepositoryTrait<StripeConnection>>,
    authorizer: Authorizer,
}

impl StripeConnectionCommandProcessor {
    pub fn new(repository: Rc<dyn AggregateRepositoryTrait<StripeConnection>>) -> Self {
        Self {
            repository,
            authorizer: Authorizer::new(),
        }
    }

    pub fn handle_command(
        &self,
        command: StripeConnectionApiCommand,
        user: User,
    ) -> Result<StripeConnectionCommandResult, AppError> {
        let principal = resolve_principal(&user);
        self.authorizer.authorize(&principal, &Action::Command)?;

        let internal_only = matches!(
            command,
            StripeConnectionApiCommand::ActivateStripeConnection { .. }
                | StripeConnectionApiCommand::FailStripeConnection { .. }
        );
        if internal_only && principal != Principal::Internal {
            return Err(AppError::Forbidden(
                "Only a trusted integration callback can resolve a Stripe connection".to_string(),
            ));
        }

        let (stripe_connection_id, domain_command) = match command {
            StripeConnectionApiCommand::InitiateStripeConnection {
                organisation_id,
                environment,
            } => {
                let stripe_connection_id =
                    stripe_connection_aggregate_id(&organisation_id, environment);
                (
                    stripe_connection_id,
                    StripeConnectionCommand::Initiate {
                        stripe_connection_id,
                        organisation_id,
                        environment,
                    },
                )
            }
            StripeConnectionApiCommand::ActivateStripeConnection {
                organisation_id,
                stripe_connection_id,
                environment,
                provider_config_key,
                nango_connection_id,
                stripe_account_id,
                display_name,
            } => (
                stripe_connection_id,
                StripeConnectionCommand::Activate {
                    stripe_connection_id,
                    organisation_id,
                    environment,
                    provider_config_key,
                    nango_connection_id,
                    stripe_account_id,
                    display_name,
                },
            ),
            StripeConnectionApiCommand::FailStripeConnection {
                organisation_id,
                stripe_connection_id,
                error_code,
            } => (
                stripe_connection_id,
                StripeConnectionCommand::Fail {
                    stripe_connection_id,
                    organisation_id,
                    error_code,
                },
            ),
            StripeConnectionApiCommand::DisconnectStripeConnection {
                organisation_id,
                stripe_connection_id,
            } => (
                stripe_connection_id,
                StripeConnectionCommand::Disconnect {
                    stripe_connection_id,
                    organisation_id,
                },
            ),
        };

        let aggregate_id = domain_command.aggregate_id().to_string();
        let state = self.repository.load(&aggregate_id)?;
        let events = StripeConnection::handle_command(state.as_ref(), domain_command)?;
        if !events.is_empty() {
            let updated = apply_events(state, &events).ok_or_else(|| {
                AppError::Internal("Failed to rebuild Stripe connection after command".to_string())
            })?;
            self.repository.save(&updated, &events, user.user_id)?;
        }

        Ok(StripeConnectionCommandResult {
            stripe_connection_id,
        })
    }
}

use std::rc::Rc;

use lets_haggle_cloud_core::{
    StripeCatalogCommand as StripeCatalogApiCommand, StripeCatalogCommandResult,
    StripeCatalogSyncJob, StripeConnectionState, stripe_catalog_aggregate_id,
};
use lets_haggle_event_sourcing_rs::{Aggregate, AggregateRepositoryTrait, apply_events};
use lets_haggle_workers_shared::User;
use uuid::Uuid;

use crate::organisation::{
    authorization::{Action, Authorizer, Principal, resolve_principal},
    exceptions::AppError,
    write_side::domain::{
        stripe_catalog::{StripeCatalog, StripeCatalogCommand},
        stripe_connection::StripeConnection,
    },
};

#[derive(Clone)]
pub struct StripeCatalogCommandProcessor {
    catalog_repository: Rc<dyn AggregateRepositoryTrait<StripeCatalog>>,
    connection_repository: Rc<dyn AggregateRepositoryTrait<StripeConnection>>,
    authorizer: Authorizer,
}

impl StripeCatalogCommandProcessor {
    pub fn new(
        catalog_repository: Rc<dyn AggregateRepositoryTrait<StripeCatalog>>,
        connection_repository: Rc<dyn AggregateRepositoryTrait<StripeConnection>>,
    ) -> Self {
        Self {
            catalog_repository,
            connection_repository,
            authorizer: Authorizer::new(),
        }
    }

    pub fn handle_command(
        &self,
        command: StripeCatalogApiCommand,
        user: User,
    ) -> Result<StripeCatalogCommandResult, AppError> {
        let principal = resolve_principal(&user);
        self.authorizer.authorize(&principal, &Action::Command)?;
        let internal_only = matches!(
            command,
            StripeCatalogApiCommand::RecordStripeCatalogSyncSucceeded { .. }
                | StripeCatalogApiCommand::RecordStripeCatalogSyncFailed { .. }
        );
        if internal_only && principal != Principal::Internal {
            return Err(AppError::Forbidden(
                "Only the catalog integration can record synchronization results".into(),
            ));
        }

        let (stripe_catalog_id, domain_command, requested_sync_id) = match command {
            StripeCatalogApiCommand::RequestStripeCatalogSync {
                organisation_id,
                stripe_connection_id,
            } => {
                let connection = self
                    .connection_repository
                    .load(&stripe_connection_id.to_string())?
                    .ok_or_else(|| AppError::NotFound("Stripe connection not found".into()))?;
                if connection.organisation_id() != organisation_id
                    || connection.state() != StripeConnectionState::Active
                {
                    return Err(AppError::BadRequest(
                        "Stripe must be connected before refreshing its catalog".into(),
                    ));
                }
                let nango_connection_id = connection
                    .nango_connection_id()
                    .ok_or_else(|| AppError::BadRequest("Stripe authorization is missing".into()))?
                    .to_string();
                let stripe_account_id = connection
                    .stripe_account_id()
                    .ok_or_else(|| {
                        AppError::BadRequest("Verified Stripe account is missing".into())
                    })?
                    .to_string();
                let provider_config_key = connection
                    .provider_config_key()
                    .ok_or_else(|| {
                        AppError::BadRequest("Stripe authorization integration is missing".into())
                    })?
                    .to_string();
                let stripe_catalog_id = stripe_catalog_aggregate_id(stripe_connection_id);
                let existing = self
                    .catalog_repository
                    .load(&stripe_catalog_id.to_string())?;
                let sync_id = existing
                    .as_ref()
                    .filter(|catalog| {
                        catalog.state() == lets_haggle_cloud_core::StripeCatalogState::Syncing
                    })
                    .map(StripeCatalog::current_sync_id)
                    .unwrap_or_else(Uuid::now_v7);
                let job = StripeCatalogSyncJob {
                    organisation_id,
                    stripe_catalog_id,
                    stripe_connection_id,
                    sync_id,
                    environment: connection.environment(),
                    provider_config_key,
                    nango_connection_id,
                    stripe_account_id,
                };
                (
                    stripe_catalog_id,
                    StripeCatalogCommand::Request { job },
                    sync_id,
                )
            }
            StripeCatalogApiCommand::RecordStripeCatalogSyncSucceeded {
                organisation_id,
                stripe_catalog_id,
                sync_id,
                products,
                prices,
            } => (
                stripe_catalog_id,
                StripeCatalogCommand::Complete {
                    organisation_id,
                    stripe_catalog_id,
                    sync_id,
                    products,
                    prices,
                },
                sync_id,
            ),
            StripeCatalogApiCommand::RecordStripeCatalogSyncFailed {
                organisation_id,
                stripe_catalog_id,
                sync_id,
                error_code,
            } => (
                stripe_catalog_id,
                StripeCatalogCommand::Fail {
                    organisation_id,
                    stripe_catalog_id,
                    sync_id,
                    error_code,
                },
                sync_id,
            ),
        };

        let aggregate_id = stripe_catalog_id.to_string();
        let state = self.catalog_repository.load(&aggregate_id)?;
        let events = StripeCatalog::handle_command(state.as_ref(), domain_command)?;
        if !events.is_empty() {
            let updated = apply_events(state, &events).ok_or_else(|| {
                AppError::Internal("Failed to rebuild Stripe catalog after command".into())
            })?;
            self.catalog_repository
                .save(&updated, &events, user.user_id)?;
        }
        Ok(StripeCatalogCommandResult {
            stripe_catalog_id,
            sync_id: requested_sync_id,
        })
    }
}

use std::rc::Rc;

use lets_haggle_cloud_core::{
    OfferCommand as OfferApiCommand, OfferCommandResult, offer_aggregate_id,
};
use lets_haggle_event_sourcing_rs::{Aggregate, AggregateRepositoryTrait, apply_events};
use lets_haggle_workers_shared::User;

use crate::organisation::{
    authorization::{Action, Authorizer, resolve_principal},
    exceptions::AppError,
    offer_id::{mint_offer_id, parse_offer_id},
    write_side::domain::offer::{Offer, OfferCommand},
};

#[derive(Clone)]
pub struct OfferCommandProcessor {
    repository: Rc<dyn AggregateRepositoryTrait<Offer>>,
    authorizer: Authorizer,
}

impl OfferCommandProcessor {
    pub fn new(repository: Rc<dyn AggregateRepositoryTrait<Offer>>) -> Self {
        Self {
            repository,
            authorizer: Authorizer::new(),
        }
    }

    pub fn handle_command(
        &self,
        command: OfferApiCommand,
        user: User,
    ) -> Result<OfferCommandResult, AppError> {
        let principal = resolve_principal(&user);
        self.authorizer
            .authorize(&principal, &Action::ManageOffers)?;

        let (offer_id, domain_command) = match command {
            OfferApiCommand::CreateOffer {
                organisation_id,
                configuration,
            } => {
                let offer_id = mint_offer_id(&organisation_id)?;
                let offer_aggregate_id = offer_aggregate_id(&offer_id);
                (
                    offer_id.clone(),
                    OfferCommand::Create {
                        offer_aggregate_id,
                        offer_id,
                        organisation_id,
                        owner_user_id: user.user_id.clone(),
                        configuration,
                    },
                )
            }
            OfferApiCommand::UpdateOffer {
                organisation_id,
                offer_id,
                expected_config_version,
                configuration,
            } => {
                ensure_route(&offer_id, &organisation_id)?;
                let offer_aggregate_id = offer_aggregate_id(&offer_id);
                (
                    offer_id.clone(),
                    OfferCommand::Update {
                        offer_aggregate_id,
                        organisation_id,
                        offer_id,
                        expected_config_version,
                        configuration,
                    },
                )
            }
            OfferApiCommand::ActivateOffer {
                organisation_id,
                offer_id,
                expected_config_version,
            } => {
                ensure_route(&offer_id, &organisation_id)?;
                let offer_aggregate_id = offer_aggregate_id(&offer_id);
                (
                    offer_id.clone(),
                    OfferCommand::Activate {
                        offer_aggregate_id,
                        organisation_id,
                        offer_id,
                        expected_config_version,
                    },
                )
            }
            OfferApiCommand::PauseOffer {
                organisation_id,
                offer_id,
            } => {
                ensure_route(&offer_id, &organisation_id)?;
                let offer_aggregate_id = offer_aggregate_id(&offer_id);
                (
                    offer_id.clone(),
                    OfferCommand::Pause {
                        offer_aggregate_id,
                        organisation_id,
                        offer_id,
                    },
                )
            }
        };

        let aggregate_id = domain_command.aggregate_id().to_string();
        let state = self.repository.load(&aggregate_id)?;
        if let Some(offer) = &state
            && offer.owner_user_id() != user.user_id
        {
            return Err(AppError::Forbidden(
                "Only the offer creator can change this offer".to_string(),
            ));
        }
        let events = Offer::handle_command(state.as_ref(), domain_command)?;
        if !events.is_empty() {
            let updated = apply_events(state, &events).ok_or_else(|| {
                AppError::Internal("Failed to rebuild offer after command".to_string())
            })?;
            self.repository.save(&updated, &events, user.user_id)?;
        }

        Ok(OfferCommandResult { offer_id })
    }
}

fn ensure_route(offer_id: &str, organisation_id: &str) -> Result<(), AppError> {
    let parsed = parse_offer_id(offer_id)?;
    if parsed.organisation_id != organisation_id {
        return Err(AppError::NotFound("Offer not found".to_string()));
    }
    Ok(())
}

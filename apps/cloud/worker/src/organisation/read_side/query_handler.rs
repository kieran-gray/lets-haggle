use lets_haggle_cloud_core::{ApiQuery, HaggleSessionQuery, OfferQuery};
use lets_haggle_workers_shared::User;
use serde_json::Value;

use crate::organisation::{
    authorization::{Action, Authorizer, QueryAction, resolve_principal},
    exceptions::AppError,
    read_side::read_models::{
        offers::OfferRepositoryTrait, owner_haggles::OwnerHagglesRepositoryTrait,
    },
    setup::state::ReadModel,
};

pub struct QueryHandler<'a> {
    read_model: &'a ReadModel,
    authorizer: Authorizer,
}

impl<'a> QueryHandler<'a> {
    pub fn new(read_model: &'a ReadModel) -> Self {
        Self {
            read_model,
            authorizer: Authorizer::new(),
        }
    }

    pub fn handle(&self, query: ApiQuery, user: &User) -> Result<Value, AppError> {
        let action = match &query {
            ApiQuery::Offer(query) => Action::Query(QueryAction::from(query)),
            ApiQuery::HaggleSession(HaggleSessionQuery::ListOwnerHaggles { .. }) => {
                Action::Query(QueryAction::ListOwnerHaggles)
            }
            ApiQuery::HaggleSession(_) => {
                return Err(AppError::NotFound(
                    "Haggle detail queries belong to the session".to_string(),
                ));
            }
        };
        self.authorizer
            .authorize(&resolve_principal(user), &action)?;
        match query {
            ApiQuery::Offer(query) => self.handle_offer(&query, &user.user_id),
            ApiQuery::HaggleSession(HaggleSessionQuery::ListOwnerHaggles { .. }) => {
                Ok(serde_json::to_value(
                    self.read_model
                        .owner_haggles_repository
                        .list_for_owner(&user.user_id)?,
                )?)
            }
            ApiQuery::HaggleSession(_) => Err(AppError::NotFound(
                "Haggle detail queries belong to the session".to_string(),
            )),
        }
    }

    fn handle_offer(&self, query: &OfferQuery, owner_user_id: &str) -> Result<Value, AppError> {
        match query {
            OfferQuery::ListOffers { .. } => Ok(serde_json::to_value(
                self.read_model
                    .offer_repository
                    .list_for_owner(owner_user_id)?,
            )?),
            OfferQuery::GetOffer { offer_id, .. } => {
                let offer = self.read_model.offer_repository.get(offer_id)?;
                if offer
                    .as_ref()
                    .is_some_and(|model| model.owner_user_id != owner_user_id)
                {
                    return Err(AppError::NotFound("Offer not found".to_string()));
                }
                Ok(serde_json::to_value(offer)?)
            }
        }
    }
}

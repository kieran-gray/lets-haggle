use lets_haggle_cloud_core::{
    ApiQuery, HaggleSessionQuery, OfferQuery, StripeCatalogQuery, StripeConnectionQuery,
};
use lets_haggle_workers_shared::User;
use serde::Serialize;
use serde_json::Value;

use crate::organisation::{
    authorization::{Action, Authorizer, QueryAction, resolve_principal},
    exceptions::AppError,
    read_side::read_models::{
        offers::{OfferReadModel, OfferRepositoryTrait},
        owner_haggles::OwnerHagglesRepositoryTrait,
        stripe_catalogs::{StripeCatalogOwnerReadModel, StripeCatalogRepositoryTrait},
        stripe_connections::{
            StripeConnectionIntegrationReadModel, StripeConnectionOwnerReadModel,
            StripeConnectionReadModel, StripeConnectionRepositoryTrait,
        },
    },
    setup::state::ReadModel,
};

#[derive(Serialize)]
struct OfferWorkbenchReadModel {
    offer: Option<OfferReadModel>,
    stripe_connections: Vec<StripeConnectionOwnerReadModel>,
    stripe_catalogs: Vec<StripeCatalogOwnerReadModel>,
}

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
            ApiQuery::StripeConnection(query) => Action::Query(QueryAction::from(query)),
            ApiQuery::StripeCatalog(query) => Action::Query(QueryAction::from(query)),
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
            ApiQuery::StripeConnection(query) => self.handle_stripe_connection(&query),
            ApiQuery::StripeCatalog(query) => self.handle_stripe_catalog(&query),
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

    fn handle_stripe_connection(&self, query: &StripeConnectionQuery) -> Result<Value, AppError> {
        match query {
            StripeConnectionQuery::ListStripeConnections { organisation_id } => {
                let connections = self
                    .read_model
                    .stripe_connection_repository
                    .list_for_organisation(organisation_id)?
                    .into_iter()
                    .map(|connection| self.owner_connection(connection))
                    .collect::<Result<Vec<_>, AppError>>()?;
                Ok(serde_json::to_value(connections)?)
            }
            StripeConnectionQuery::GetStripeConnection {
                organisation_id,
                stripe_connection_id,
            } => {
                let connection = self
                    .read_model
                    .stripe_connection_repository
                    .get(&stripe_connection_id.to_string())?;
                if connection
                    .as_ref()
                    .is_some_and(|model| model.organisation_id != *organisation_id)
                {
                    return Err(AppError::NotFound(
                        "Stripe connection not found".to_string(),
                    ));
                }
                Ok(serde_json::to_value(
                    connection
                        .map(|connection| self.owner_connection(connection))
                        .transpose()?,
                )?)
            }
            StripeConnectionQuery::ResolveStripeConnectionForIntegration {
                organisation_id,
                stripe_connection_id,
            } => {
                let connection = self
                    .read_model
                    .stripe_connection_aggregate_repository
                    .load(&stripe_connection_id.to_string())?;
                if connection
                    .as_ref()
                    .is_some_and(|aggregate| aggregate.organisation_id() != organisation_id)
                {
                    return Err(AppError::NotFound(
                        "Stripe connection not found".to_string(),
                    ));
                }
                Ok(serde_json::to_value(
                    connection
                        .as_ref()
                        .map(StripeConnectionIntegrationReadModel::from),
                )?)
            }
        }
    }

    fn owner_connection(
        &self,
        connection: StripeConnectionReadModel,
    ) -> Result<StripeConnectionOwnerReadModel, AppError> {
        let catalog = self
            .read_model
            .stripe_catalog_repository
            .get_by_connection(&connection.stripe_connection_id.to_string())?
            .as_ref()
            .map(Into::into);
        Ok(StripeConnectionOwnerReadModel {
            connection,
            catalog,
        })
    }

    fn handle_stripe_catalog(&self, query: &StripeCatalogQuery) -> Result<Value, AppError> {
        match query {
            StripeCatalogQuery::GetStripeCatalog {
                organisation_id,
                stripe_connection_id,
            } => {
                let catalog = self
                    .read_model
                    .stripe_catalog_repository
                    .get_by_connection(&stripe_connection_id.to_string())?;
                if catalog
                    .as_ref()
                    .is_some_and(|catalog| catalog.organisation_id != *organisation_id)
                {
                    return Err(AppError::NotFound("Stripe catalog not found".into()));
                }
                Ok(serde_json::to_value(catalog)?)
            }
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
            OfferQuery::GetOfferWorkbench {
                organisation_id,
                offer_id,
            } => {
                let offer = offer_id
                    .as_ref()
                    .map(|offer_id| self.read_model.offer_repository.get(offer_id))
                    .transpose()?
                    .flatten();
                if offer
                    .as_ref()
                    .is_some_and(|model| model.owner_user_id != owner_user_id)
                {
                    return Err(AppError::NotFound("Offer not found".to_string()));
                }
                let connection_models = self
                    .read_model
                    .stripe_connection_repository
                    .list_for_organisation(organisation_id)?;
                let mut stripe_connections = Vec::with_capacity(connection_models.len());
                let mut stripe_catalogs = Vec::with_capacity(connection_models.len());
                for connection in connection_models {
                    let catalog = self
                        .read_model
                        .stripe_catalog_repository
                        .get_by_connection(&connection.stripe_connection_id.to_string())?;
                    if let Some(catalog) = catalog.as_ref() {
                        stripe_catalogs.push(StripeCatalogOwnerReadModel::from(catalog));
                    }
                    stripe_connections.push(StripeConnectionOwnerReadModel {
                        connection,
                        catalog: catalog.as_ref().map(Into::into),
                    });
                }
                Ok(serde_json::to_value(OfferWorkbenchReadModel {
                    offer,
                    stripe_connections,
                    stripe_catalogs,
                })?)
            }
        }
    }
}

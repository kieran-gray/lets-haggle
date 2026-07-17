use lets_haggle_cloud_core::{HaggleSessionQuery, haggle_session_aggregate_id};
use lets_haggle_workers_shared::User;
use serde_json::Value;

use crate::haggle_session::{
    authorization::is_internal,
    exceptions::AppError,
    read_side::read_models::haggle_session::{merchant_agreement_view, participant_view},
    setup::state::ReadModel,
};

pub struct QueryHandler<'a> {
    read_model: &'a ReadModel,
}

impl<'a> QueryHandler<'a> {
    pub fn new(read_model: &'a ReadModel) -> Self {
        Self { read_model }
    }

    pub fn handle(&self, query: HaggleSessionQuery, user: &User) -> Result<Value, AppError> {
        let (session_id, merchant_agreement) = match query {
            HaggleSessionQuery::GetOwnerHaggle { session_id, .. }
            | HaggleSessionQuery::GetCustomerHaggle { session_id, .. } => (session_id, None),
            HaggleSessionQuery::GetMerchantAgreement {
                organisation_id,
                session_id,
                agreement_id,
            } => (session_id, Some((organisation_id, agreement_id))),
            HaggleSessionQuery::ListOwnerHaggles { .. } => {
                return Err(AppError::BadRequest(
                    "Owner inbox queries belong to the organisation".to_string(),
                ));
            }
        };
        let session = self
            .read_model
            .aggregate_repository
            .load(&haggle_session_aggregate_id(&session_id).to_string())?
            .ok_or_else(|| AppError::NotFound("Haggle session not found".to_string()))?;
        if let Some((organisation_id, agreement_id)) = merchant_agreement {
            if !is_internal(user) || session.initialization().organisation_id != organisation_id {
                return Err(AppError::NotFound("Agreement not found".to_string()));
            }
            return merchant_agreement_view(&session, &agreement_id)
                .map_err(|_error| AppError::NotFound("Agreement not found".to_string()))
                .and_then(|agreement| {
                    serde_json::to_value(agreement)
                        .map_err(|error| AppError::Internal(error.to_string()))
                });
        }
        participant_view(&session, user)
    }
}

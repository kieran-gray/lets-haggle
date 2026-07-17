use lets_haggle_cloud_core::ParticipantRole;
use lets_haggle_workers_shared::User;

use crate::haggle_session::{
    exceptions::AppError, write_side::domain::haggle_session::HaggleSession,
};

pub fn is_internal(user: &User) -> bool {
    user.user_id.starts_with("lets-haggle-internal")
}

pub fn require_internal(user: &User) -> Result<(), AppError> {
    if !is_internal(user) {
        return Err(AppError::Forbidden(
            "This action requires an internal gateway".to_string(),
        ));
    }
    Ok(())
}

pub fn ensure_org(session: &HaggleSession, user: &User) -> Result<(), AppError> {
    if is_internal(user)
        || user.organisation_id.as_deref()
            == Some(session.initialization().organisation_id.as_str())
    {
        return Ok(());
    }
    Err(AppError::NotFound("Haggle session not found".to_string()))
}

pub fn participant(session: &HaggleSession, user: &User) -> Result<ParticipantRole, AppError> {
    if user.user_id == session.initialization().owner_user_id
        && user.organisation_id.as_deref()
            == Some(session.initialization().organisation_id.as_str())
    {
        return Ok(ParticipantRole::Owner);
    }
    let role = user.organisation_role.as_deref().unwrap_or_default();
    let token_version = role
        .strip_prefix("haggle:customer:")
        .and_then(|value| value.parse::<u64>().ok());
    if user.user_id == session.initialization().customer_participant_id
        && token_version == Some(session.customer_token_version())
    {
        return Ok(ParticipantRole::Customer);
    }
    Err(AppError::Forbidden(
        "This participant cannot access the haggle".to_string(),
    ))
}

pub fn authorize_view(session: &HaggleSession, user: &User) -> Result<ParticipantRole, AppError> {
    ensure_org(session, user)?;
    participant(session, user)
}

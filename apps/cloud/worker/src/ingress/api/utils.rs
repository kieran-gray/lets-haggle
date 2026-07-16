use anyhow::Result;
use lets_haggle_workers_shared::clients::worker_clients::auth::User;

use crate::ingress::api::exceptions::ApiError;

pub fn ensure_org_matches(user: &User, organisation_id: &str) -> Result<(), ApiError> {
    match user.organisation_id.as_deref() {
        Some(org) if org == organisation_id => Ok(()),
        _ => Err(ApiError::Forbidden(format!(
            "Not authorised for organisation {organisation_id}"
        ))),
    }
}

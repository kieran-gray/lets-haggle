use std::collections::HashSet;

use crate::organisation::authorization::{
    Action, Capability, DenyReason, Principal, capabilities_for, required_capability,
};

#[derive(Clone, Copy)]
pub struct Authorizer;

impl Authorizer {
    pub fn new() -> Self {
        Self
    }

    pub fn authorize(&self, principal: &Principal, action: &Action) -> Result<(), DenyReason> {
        if *principal == Principal::Unassociated {
            return Err(DenyReason::Unassociated);
        }

        let required = required_capability(action);
        let granted = capabilities_for(principal);
        Self::check_permissions(&granted, &required)
    }

    fn check_permissions(
        granted: &HashSet<Capability>,
        required: &Capability,
    ) -> Result<(), DenyReason> {
        if granted.contains(required) {
            Ok(())
        } else {
            Err(DenyReason::MissingCapability(*required))
        }
    }
}

impl Default for Authorizer {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organisation::authorization::{QueryAction, resolve_principal};
    use lets_haggle_workers_shared::User;

    fn user(user_id: &str, role: Option<&str>) -> User {
        User {
            user_id: user_id.to_string(),
            email: None,
            phone_number: None,
            first_name: None,
            last_name: None,
            name: None,
            organisation_id: None,
            organisation_role: role.map(str::to_string),
        }
    }

    #[test]
    fn admin_can_write() {
        let auth = Authorizer::new();
        let principal = resolve_principal(&user("user-1", Some("Admin")));
        let action = Action::Command;
        assert!(auth.authorize(&principal, &action).is_ok());
    }

    #[test]
    fn admin_can_read_offers() {
        let auth = Authorizer::new();
        let principal = resolve_principal(&user("user-1", Some("Admin")));
        let action = Action::Query(QueryAction::ListOffers);
        assert!(auth.authorize(&principal, &action).is_ok());
    }

    #[test]
    fn only_internal_callers_can_resolve_integration_credentials() {
        let auth = Authorizer::new();
        let admin = resolve_principal(&user("user-1", Some("Admin")));
        let internal = resolve_principal(&User::internal("stripe-integration"));
        let action = Action::Query(QueryAction::ResolveStripeConnectionForIntegration);

        assert!(auth.authorize(&admin, &action).is_err());
        assert!(auth.authorize(&internal, &action).is_ok());
    }

    #[test]
    fn member_cannot_read_owner_offers() {
        let auth = Authorizer::new();
        let principal = resolve_principal(&user("user-1", Some("member")));
        let action = Action::Query(QueryAction::ListOffers);
        assert!(auth.authorize(&principal, &action).is_err());
    }

    #[test]
    fn member_cannot_write() {
        let auth = Authorizer::new();
        let principal = resolve_principal(&user("user-1", Some("member")));
        let action = Action::Command;
        assert_eq!(
            auth.authorize(&principal, &action),
            Err(DenyReason::MissingCapability(
                Capability::ManageOrganisation
            ))
        );
    }

    #[test]
    fn unassociated_is_denied() {
        let auth = Authorizer::new();
        let principal = resolve_principal(&user("user-1", None));
        let action = Action::Query(QueryAction::ListOffers);
        assert_eq!(
            auth.authorize(&principal, &action),
            Err(DenyReason::Unassociated)
        );
    }

    #[test]
    fn resolve_principal_identifies_internal() {
        let principal = resolve_principal(&user("lets-haggle-internal-mailer", None));
        assert_eq!(principal, Principal::Internal);
    }
}

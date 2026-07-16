use std::collections::HashSet;

use crate::organisation::authorization::{Action, Principal, QueryAction};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Capability {
    ManageOrganisation,
    ManageOffers,
    ReadOffers,
    ReadHaggles,
}

pub fn capabilities_for(principal: &Principal) -> HashSet<Capability> {
    match principal {
        Principal::Admin | Principal::Internal => HashSet::from([
            Capability::ManageOrganisation,
            Capability::ManageOffers,
            Capability::ReadOffers,
            Capability::ReadHaggles,
        ]),
        Principal::Member | Principal::Unassociated => HashSet::new(),
    }
}

pub fn required_capability(action: &Action) -> Capability {
    match action {
        Action::Command => Capability::ManageOrganisation,
        Action::ManageOffers => Capability::ManageOffers,
        Action::Query(QueryAction::ListOffers | QueryAction::GetOffer) => Capability::ReadOffers,
        Action::Query(QueryAction::ListOwnerHaggles) => Capability::ReadHaggles,
    }
}

use lets_haggle_workers_shared::User;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Principal {
    Admin,
    Member,
    Internal,
    Unassociated,
}

pub fn resolve_principal(user: &User) -> Principal {
    if user.user_id.starts_with("lets-haggle-internal") {
        return Principal::Internal;
    }

    let Some(org_role) = user.organisation_role.clone() else {
        return Principal::Unassociated;
    };

    match org_role.to_ascii_lowercase().as_ref() {
        "owner" | "admin" | "org:admin" => Principal::Admin,
        "member" | "org:member" => Principal::Member,
        _ => Principal::Unassociated,
    }
}

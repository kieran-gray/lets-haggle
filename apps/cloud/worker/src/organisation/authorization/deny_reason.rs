use std::{
    error::Error,
    fmt::{Display, Formatter, Result},
};

use crate::organisation::authorization::Capability;

#[derive(Debug, Clone, PartialEq)]
pub enum DenyReason {
    Unassociated,
    MissingCapability(Capability),
}

impl Display for DenyReason {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        match self {
            DenyReason::Unassociated => write!(f, "Not associated with this organisation"),
            DenyReason::MissingCapability(cap) => {
                write!(f, "Missing required capability: {cap:?}")
            }
        }
    }
}

impl Error for DenyReason {}

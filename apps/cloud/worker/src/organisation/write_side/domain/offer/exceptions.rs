use std::{error::Error, fmt};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OfferDomainError {
    NotFound,
    AlreadyExists,
    VersionConflict,
    InvalidCommand(String),
}

impl fmt::Display for OfferDomainError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => write!(f, "Offer not found"),
            Self::AlreadyExists => write!(f, "Offer already exists"),
            Self::VersionConflict => write!(f, "Offer configuration has changed"),
            Self::InvalidCommand(message) => write!(f, "{message}"),
        }
    }
}

impl Error for OfferDomainError {}

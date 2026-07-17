use std::{error::Error, fmt};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StripeCatalogDomainError {
    NotFound,
    InvalidCommand(String),
}

impl fmt::Display for StripeCatalogDomainError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => write!(formatter, "Stripe catalog not found"),
            Self::InvalidCommand(message) => write!(formatter, "{message}"),
        }
    }
}

impl Error for StripeCatalogDomainError {}

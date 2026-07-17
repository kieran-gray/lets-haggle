use std::{error::Error, fmt};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StripeConnectionDomainError {
    NotFound,
    AlreadyExists,
    AccountMismatch,
    InvalidCommand(String),
}

impl fmt::Display for StripeConnectionDomainError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound => write!(formatter, "Stripe connection not found"),
            Self::AlreadyExists => write!(formatter, "Stripe connection already exists"),
            Self::AccountMismatch => write!(
                formatter,
                "Reconnect must authorize the same Stripe account"
            ),
            Self::InvalidCommand(message) => write!(formatter, "{message}"),
        }
    }
}

impl Error for StripeConnectionDomainError {}

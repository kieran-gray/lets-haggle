use std::{error::Error, fmt};

#[derive(Debug)]
pub enum HaggleSessionError {
    AlreadyExists,
    NotFound,
    Forbidden,
    IdentityMismatch,
    VersionConflict,
    ProposalConflict,
    CheckoutConflict(&'static str),
    SessionClosed,
    InvalidProposal(String),
    InvalidResumeSecret,
}

impl fmt::Display for HaggleSessionError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyExists => write!(formatter, "Haggle session already exists"),
            Self::NotFound => write!(formatter, "Haggle session not found"),
            Self::Forbidden => write!(formatter, "This participant cannot take that action"),
            Self::IdentityMismatch => write!(formatter, "Haggle session identity does not match"),
            Self::VersionConflict => write!(formatter, "The haggle changed. Reload and try again"),
            Self::ProposalConflict => {
                write!(formatter, "The proposal changed. Reload and try again")
            }
            Self::CheckoutConflict(field) => {
                write!(formatter, "Checkout result does not match {field}")
            }
            Self::SessionClosed => write!(formatter, "This haggle is closed"),
            Self::InvalidProposal(message) => write!(formatter, "{message}"),
            Self::InvalidResumeSecret => {
                write!(formatter, "This resume link is no longer available")
            }
        }
    }
}

impl Error for HaggleSessionError {}

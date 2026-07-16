use std::{error::Error, fmt};

#[derive(Debug)]
pub enum SessionRequestDomainError {
    AlreadyExists,
    NotFound,
    IdentityMismatch,
}

impl fmt::Display for SessionRequestDomainError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyExists => {
                write!(
                    formatter,
                    "Session request already exists with different input"
                )
            }
            Self::NotFound => write!(formatter, "Session request not found"),
            Self::IdentityMismatch => write!(formatter, "Session request identity does not match"),
        }
    }
}

impl Error for SessionRequestDomainError {}

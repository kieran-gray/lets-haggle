use base64::{Engine, prelude::BASE64_URL_SAFE_NO_PAD};
use rand::{TryRngCore, rngs::OsRng};

use crate::organisation::exceptions::AppError;

const LIVE_PREFIX: &str = "hgl_live";
const TEST_PREFIX: &str = "hgl_test";

pub fn mint_session_id(test_mode: bool) -> Result<String, AppError> {
    let mut token = [0_u8; 16];
    OsRng
        .try_fill_bytes(&mut token)
        .map_err(|error| AppError::Internal(format!("Could not mint session ID: {error}")))?;
    let prefix = if test_mode { TEST_PREFIX } else { LIVE_PREFIX };
    Ok(format!("{prefix}.{}", BASE64_URL_SAFE_NO_PAD.encode(token)))
}

pub fn validate_session_id(session_id: &str) -> Result<(), AppError> {
    if session_id.len() > 64 {
        return invalid();
    }
    let mut segments = session_id.split('.');
    let (Some(prefix), Some(token)) = (segments.next(), segments.next()) else {
        return invalid();
    };
    if segments.next().is_some() || !matches!(prefix, LIVE_PREFIX | TEST_PREFIX) {
        return invalid();
    }
    let bytes = BASE64_URL_SAFE_NO_PAD
        .decode(token)
        .map_err(|_decode_error| invalid_error())?;
    if bytes.len() != 16 || BASE64_URL_SAFE_NO_PAD.encode(bytes) != token {
        return invalid();
    }
    Ok(())
}

fn invalid() -> Result<(), AppError> {
    Err(invalid_error())
}

fn invalid_error() -> AppError {
    AppError::NotFound("Session not found".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minted_ids_are_canonical_and_random() {
        let first = mint_session_id(true).expect("first session ID");
        let second = mint_session_id(true).expect("second session ID");
        assert_ne!(first, second);
        assert!(validate_session_id(&first).is_ok());
    }

    #[test]
    fn rejects_non_canonical_ids() {
        assert!(validate_session_id("hgl_live.short").is_err());
        assert!(validate_session_id("hgl_preview.AAAAAAAAAAAAAAAAAAAAAA").is_err());
        assert!(validate_session_id("hgl_live.AAAAAAAAAAAAAAAAAAAAAA.extra").is_err());
    }
}

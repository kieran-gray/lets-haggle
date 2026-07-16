use base64::{Engine, engine::general_purpose::URL_SAFE_NO_PAD};
use rand::{TryRngCore, rngs::OsRng};

use crate::organisation::exceptions::AppError;

pub struct ParsedOfferId {
    pub organisation_id: String,
}

pub fn mint_offer_id(organisation_id: &str) -> Result<String, AppError> {
    if organisation_id.is_empty() || organisation_id.len() > 256 {
        return Err(AppError::BadRequest(
            "Organisation identifier is not valid for an offer".to_string(),
        ));
    }
    let mut token = [0_u8; 16];
    OsRng
        .try_fill_bytes(&mut token)
        .map_err(|error| AppError::Internal(format!("Failed to mint offer ID: {error}")))?;
    Ok(format!(
        "ofr_live.{}.{}",
        URL_SAFE_NO_PAD.encode(organisation_id.as_bytes()),
        URL_SAFE_NO_PAD.encode(token)
    ))
}

pub fn parse_offer_id(offer_id: &str) -> Result<ParsedOfferId, AppError> {
    if offer_id.len() > 512 {
        return Err(AppError::BadRequest(
            "Offer identifier is too long".to_string(),
        ));
    }
    let mut segments = offer_id.split('.');
    let prefix = segments.next();
    let organisation = segments.next();
    let token = segments.next();
    if segments.next().is_some()
        || !matches!(prefix, Some("ofr_live" | "ofr_test"))
        || organisation.is_none()
        || token.is_none()
    {
        return Err(AppError::BadRequest(
            "Offer identifier has an invalid format".to_string(),
        ));
    }

    let organisation_segment = organisation.unwrap_or_default();
    let organisation_bytes = URL_SAFE_NO_PAD
        .decode(organisation_segment)
        .map_err(|_error| AppError::BadRequest("Offer identifier is not valid".to_string()))?;
    if organisation_bytes.is_empty()
        || organisation_bytes.len() > 256
        || URL_SAFE_NO_PAD.encode(&organisation_bytes) != organisation_segment
    {
        return Err(AppError::BadRequest(
            "Offer identifier is not valid".to_string(),
        ));
    }
    let organisation_id = String::from_utf8(organisation_bytes)
        .map_err(|_error| AppError::BadRequest("Offer identifier is not valid".to_string()))?;

    let token_segment = token.unwrap_or_default();
    let token_bytes = URL_SAFE_NO_PAD
        .decode(token_segment)
        .map_err(|_error| AppError::BadRequest("Offer identifier is not valid".to_string()))?;
    if token_bytes.len() != 16 || URL_SAFE_NO_PAD.encode(&token_bytes) != token_segment {
        return Err(AppError::BadRequest(
            "Offer identifier is not valid".to_string(),
        ));
    }

    Ok(ParsedOfferId { organisation_id })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn minted_ids_route_to_the_source_organisation() {
        let offer_id = mint_offer_id("org_2abc").unwrap();
        let parsed = parse_offer_id(&offer_id).unwrap();
        assert_eq!(parsed.organisation_id, "org_2abc");
    }

    #[test]
    fn rejects_non_canonical_and_short_tokens() {
        assert!(parse_offer_id("ofr_live.b3Jn._w==").is_err());
        assert!(parse_offer_id("offer.b3Jn.AAAAAAAAAAAAAAAAAAAAAA").is_err());
        assert!(parse_offer_id("ofr_live.b3Jn.AA").is_err());
    }
}

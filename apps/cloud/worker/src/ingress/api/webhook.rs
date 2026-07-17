use hmac::{Hmac, Mac};
use sha2::Sha256;

pub fn verify_hmac_sha256(secret: &str, body: &str, provided_hex: Option<&str>) -> bool {
    let Some(provided) = provided_hex else {
        return false;
    };
    let Ok(provided_bytes) = hex::decode(provided) else {
        return false;
    };
    let Ok(mut mac) = Hmac::<Sha256>::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(body.as_bytes());
    mac.verify_slice(&provided_bytes).is_ok()
}

#[cfg(test)]
mod tests {
    use hmac::{Hmac, Mac};
    use sha2::Sha256;

    use super::verify_hmac_sha256;

    #[test]
    fn nango_hmac_rejects_missing_invalid_and_tampered_signatures() {
        let mut mac = Hmac::<Sha256>::new_from_slice(b"secret").expect("hmac key");
        mac.update(b"payload");
        let signature = hex::encode(mac.finalize().into_bytes());

        assert!(verify_hmac_sha256("secret", "payload", Some(&signature)));
        assert!(!verify_hmac_sha256("secret", "payload", None));
        assert!(!verify_hmac_sha256("secret", "changed", Some(&signature)));
        assert!(!verify_hmac_sha256("secret", "payload", Some("invalid")));
    }
}

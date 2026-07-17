use lets_haggle_workers_shared::User;
use worker::{Request, Result};

pub fn extract_auth_context(req: &Request) -> Result<User> {
    let user_json = req
        .headers()
        .get("X-User-Info")?
        .ok_or_else(|| worker::Error::RustError("Missing X-User-Info header".into()))?;
    serde_json::from_str::<User>(&user_json)
        .map_err(|error| worker::Error::RustError(format!("Invalid user info: {error}")))
}

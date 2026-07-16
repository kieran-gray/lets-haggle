use tracing::error;
use worker::{Result, WebSocket};

use super::schemas::WebSocketAttachment;

pub fn extract_attachment_from_websocket(ws: &WebSocket) -> Result<WebSocketAttachment> {
    match ws.deserialize_attachment() {
        Ok(Some(attachment)) => Ok(attachment),
        Ok(None) => {
            let error = "No realtime state found in WebSocket attachment";
            error!(error);
            Err(worker::Error::RustError(error.to_string()))
        }
        Err(e) => {
            let error = format!("Failed to deserialize WebSocket attachment: {e}");
            error!(error);
            Err(worker::Error::RustError(error))
        }
    }
}

use crate::client::Http;
use crate::error::Result;
use crate::schemas::Created;
use serde_json::json;
use std::sync::Arc;

#[derive(Clone)]
pub struct ChatResource(pub(crate) Arc<Http>);

impl ChatResource {
    /// Sends a text message as you to a group you belong to. The id is the one in its address,
    /// `/chat/thread/{id}`.
    pub fn send_message(&self, thread_public_id: &str, message: &str) -> Result<Created> {
        self.0.json(
            "POST",
            "/api/v1/client/chat/thread/message",
            &json!({ "thread_public_id": thread_public_id, "message": message }),
        )
    }
}

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize)]
pub struct WebhookEndpoint {
    pub id: String,
    pub name: String,
    pub url: String,
    pub event_types: Vec<String>,
    pub is_active: bool,
    /// Only in the answers of `create` and `rotate_secret`.
    pub secret: Option<String>,
    pub created_at: String,
    pub updated_at: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct WebhookDelivery {
    pub id: String,
    pub endpoint_id: String,
    pub event_id: String,
    pub event_type: String,
    /// The JSON body that was sent.
    pub payload: serde_json::Value,
    pub response_status_code: Option<i64>,
    pub response_body: Option<String>,
    pub attempt_count: i64,
    pub dispatched_at: String,
    pub succeeded_at: Option<String>,
    pub failed_at: Option<String>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct CreateWebhookRequest {
    pub name: String,
    pub url: String,
    /// Event names from the webhook guide, such as `COMMENT_CREATED`.
    pub event_types: Vec<String>,
    /// Left out, the endpoint is active.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct UpdateWebhookRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub event_types: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}

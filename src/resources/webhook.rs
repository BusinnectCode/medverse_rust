use crate::client::{query, Http};
use crate::error::Result;
use crate::schemas::{
    CreateWebhookRequest, UpdateWebhookRequest, WebhookDelivery, WebhookEndpoint,
};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

const PATH: &str = "/api/v1/client/outbound-webhooks";

fn one(id: &str) -> String {
    format!("{PATH}/{}", urlencoding::encode(id))
}

#[derive(Deserialize)]
struct Deliveries {
    list: Vec<WebhookDelivery>,
}

#[derive(Clone)]
pub struct WebhookResource(pub(crate) Arc<Http>);

impl WebhookResource {
    pub fn list(&self) -> Result<Vec<WebhookEndpoint>> {
        self.0.get(PATH)
    }

    /// The answer holds the signing `secret`. Store it at once; later reads leave it out.
    pub fn create(&self, request: &CreateWebhookRequest) -> Result<WebhookEndpoint> {
        self.0.json("POST", PATH, request)
    }

    pub fn get(&self, id: &str) -> Result<WebhookEndpoint> {
        self.0.get(&one(id))
    }

    /// Changes only the fields you set.
    pub fn update(&self, id: &str, changes: &UpdateWebhookRequest) -> Result<WebhookEndpoint> {
        self.0.json("PATCH", &one(id), changes)
    }

    pub fn delete(&self, id: &str) -> Result<()> {
        self.0.call("DELETE", &one(id), None).map(|_| ())
    }

    pub fn deliveries(
        &self,
        id: &str,
        limit: Option<i64>,
        offset: Option<i64>,
    ) -> Result<Vec<WebhookDelivery>> {
        let q = query(&[
            ("limit", limit.map(|v| v.to_string())),
            ("offset", offset.map(|v| v.to_string())),
        ]);
        self.0
            .get::<Deliveries>(&format!("{}/deliveries{q}", one(id)))
            .map(|d| d.list)
    }

    /// Makes a new signing secret. The old one stops working.
    pub fn rotate_secret(&self, id: &str) -> Result<WebhookEndpoint> {
        self.0
            .json("POST", &format!("{}/rotate-secret", one(id)), &json!({}))
    }
}

use crate::error::{Error, MedverseApiError, Result};
use crate::resources::*;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use std::sync::Arc;

pub const DEFAULT_BASE_URL: &str = "https://api.medverse.com";

/// Create it on a server; the token stays there.
#[derive(Clone)]
pub struct MedverseClient {
    pub account: AccountResource,
    pub blog: BlogResource,
    pub chat: ChatResource,
    pub micropost: MicropostResource,
    pub webhook: WebhookResource,
}

/// Creates a client. An empty base_url uses the hosted API.
pub fn create_client(api_token: &str, base_url: &str) -> MedverseClient {
    MedverseClient::new(base_url, api_token)
}

impl MedverseClient {
    pub fn new(base_url: &str, api_token: &str) -> Self {
        let base = if base_url.is_empty() {
            DEFAULT_BASE_URL
        } else {
            base_url
        };
        let http = Arc::new(Http {
            api_token: api_token.to_string(),
            base_url: base.trim_end_matches('/').to_string(),
            agent: ureq::AgentBuilder::new().build(),
        });
        MedverseClient {
            account: AccountResource(http.clone()),
            blog: BlogResource(http.clone()),
            chat: ChatResource(http.clone()),
            micropost: MicropostResource(http.clone()),
            webhook: WebhookResource(http),
        }
    }
}

/// Sends the requests. Every resource uses the same one.
pub(crate) struct Http {
    api_token: String,
    base_url: String,
    agent: ureq::Agent,
}

impl Http {
    pub(crate) fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        decode(self.call("GET", path, None)?)
    }

    pub(crate) fn json<T: DeserializeOwned>(
        &self,
        method: &str,
        path: &str,
        body: &impl Serialize,
    ) -> Result<T> {
        let bytes = serde_json::to_vec(body).map_err(|e| Error::Transport(e.to_string()))?;
        decode(self.call(method, path, Some(("application/json", bytes)))?)
    }

    pub(crate) fn form<T: DeserializeOwned>(&self, path: &str, form: Form) -> Result<T> {
        let content_type = format!("multipart/form-data; boundary={}", form.boundary);
        decode(self.call("POST", path, Some((&content_type, form.finish())))?)
    }

    pub(crate) fn call(
        &self,
        method: &str,
        path: &str,
        body: Option<(&str, Vec<u8>)>,
    ) -> Result<String> {
        let req = self
            .agent
            .request(method, &format!("{}{path}", self.base_url))
            .set("USER-API-TOKEN", &self.api_token);
        let res = match body {
            Some((content_type, bytes)) => req.set("Content-Type", content_type).send_bytes(&bytes),
            None => req.call(),
        };
        match res {
            Ok(r) => r.into_string().map_err(|e| Error::Transport(e.to_string())),
            Err(ureq::Error::Status(status, r)) => {
                let body = r.into_string().unwrap_or_default();
                let message = serde_json::from_str::<Value>(&body)
                    .ok()
                    .and_then(|v| v["detail"].as_str().map(String::from))
                    .unwrap_or_else(|| format!("Request failed with {status}"));
                Err(Error::Api(MedverseApiError {
                    status,
                    message,
                    body,
                }))
            }
            Err(e) => Err(Error::Transport(e.to_string())),
        }
    }
}

fn decode<T: DeserializeOwned>(text: String) -> Result<T> {
    serde_json::from_str(&text).map_err(|e| Error::Transport(e.to_string()))
}

/// Builds a query string from the values that are set.
pub(crate) fn query(values: &[(&str, Option<String>)]) -> String {
    let parts: Vec<String> = values
        .iter()
        .filter_map(|(k, v)| {
            v.as_ref()
                .map(|v| format!("{k}={}", urlencoding::encode(v)))
        })
        .collect();
    if parts.is_empty() {
        String::new()
    } else {
        format!("?{}", parts.join("&"))
    }
}

/// A multipart form.
pub(crate) struct Form {
    boundary: String,
    body: Vec<u8>,
}

impl Form {
    pub(crate) fn new() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        Form {
            boundary: format!("medverse{nanos:x}"),
            body: Vec::new(),
        }
    }

    pub(crate) fn text(&mut self, name: &str, value: &str) {
        self.part(&format!("name=\"{name}\""), None, value.as_bytes());
    }

    pub(crate) fn file(&mut self, name: &str, file_name: &str, mime: &str, data: &[u8]) {
        let file_name = file_name.replace(['"', '\r', '\n'], "");
        self.part(
            &format!("name=\"{name}\"; filename=\"{file_name}\""),
            Some(mime),
            data,
        );
    }

    fn part(&mut self, disposition: &str, mime: Option<&str>, data: &[u8]) {
        let mime = mime
            .map(|m| format!("Content-Type: {m}\r\n"))
            .unwrap_or_default();
        self.body.extend(
            format!(
                "--{}\r\nContent-Disposition: form-data; {disposition}\r\n{mime}\r\n",
                self.boundary
            )
            .into_bytes(),
        );
        self.body.extend_from_slice(data);
        self.body.extend_from_slice(b"\r\n");
    }

    fn finish(mut self) -> Vec<u8> {
        self.body
            .extend(format!("--{}--\r\n", self.boundary).into_bytes());
        self.body
    }
}

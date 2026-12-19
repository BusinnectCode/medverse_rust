use crate::client::{query, Form, Http};
use crate::error::Result;
use crate::schemas::{CreateMicropostRequest, Created, Vote};
use serde_json::json;
use std::sync::Arc;

#[derive(Clone)]
pub struct MicropostResource(pub(crate) Arc<Http>);

impl MicropostResource {
    /// Creates a post, a comment or a nested response.
    pub fn create(&self, r: &CreateMicropostRequest) -> Result<Created> {
        let list = |v: &[String]| (!v.is_empty()).then(|| json!(v).to_string());
        let flag = |v: Option<bool>| v.map(|v| v.to_string());
        let number = |v: Option<i64>| v.map(|v| v.to_string());
        let mut form = Form::new();
        for (name, value) in [
            ("body", Some(r.body.clone())),
            ("post_type", Some(r.post_type.as_str().to_string())),
            ("title", r.title.clone()),
            ("community_name", r.community_name.clone()),
            (
                "parent_micropost_public_id",
                r.parent_micropost_public_id.clone(),
            ),
            (
                "parent_micropost_comment_public_id",
                r.parent_micropost_comment_public_id.clone(),
            ),
            ("allow_comments", flag(r.allow_comments)),
            ("is_ai_generated", flag(r.is_ai_generated)),
            ("is_promotion", flag(r.is_promotion)),
            ("tags", list(&r.tags)),
            ("external_link", r.external_link.clone()),
            ("poll_options", list(&r.poll_options)),
            ("poll_multiple", flag(r.poll_multiple)),
            ("poll_duration_hours", number(r.poll_duration_hours)),
            ("ama_starts_at", r.ama_starts_at.clone()),
            ("ama_duration_hours", number(r.ama_duration_hours)),
        ] {
            if let Some(value) = value {
                form.text(name, &value);
            }
        }
        if let Some(f) = &r.file {
            let mime = f.mime_type.as_deref().unwrap_or("application/octet-stream");
            form.file("file", &f.filename, mime, &f.bytes);
        }
        self.0.form("/api/v1/client/micropost", form)
    }

    /// Deletes a post or a comment you own.
    pub fn delete(&self, public_id: &str) -> Result<()> {
        let q = query(&[("public_id", Some(public_id.to_string()))]);
        self.0
            .call("DELETE", &format!("/api/v1/client/micropost{q}"), None)
            .map(|_| ())
    }

    /// Votes, or takes your vote back when you already voted.
    pub fn vote(&self, public_id: &str) -> Result<Vote> {
        let q = query(&[("public_id", Some(public_id.to_string()))]);
        self.0.json(
            "PATCH",
            &format!("/api/v1/client/micropost/vote{q}"),
            &json!({}),
        )
    }
}

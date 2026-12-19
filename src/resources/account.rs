use crate::client::{query, Http};
use crate::error::Result;
use crate::schemas::{Community, Me, Page, PageOptions};
use std::sync::Arc;

#[derive(Clone)]
pub struct AccountResource(pub(crate) Arc<Http>);

impl AccountResource {
    /// The username the token belongs to.
    pub fn me(&self) -> Result<Me> {
        self.0.get("/api/v1/client/me")
    }

    /// The communities you are a member of.
    pub fn communities(&self, o: &PageOptions) -> Result<Page<Community>> {
        let q = query(&[
            ("skip", o.skip.map(|v| v.to_string())),
            ("limit", o.limit.map(|v| v.to_string())),
        ]);
        self.0.get(&format!("/api/v1/client/community/list{q}"))
    }

    /// Revokes the token this client uses. Every later call answers 401.
    pub fn revoke_token(&self) -> Result<()> {
        self.0
            .call("DELETE", "/api/v1/client/api-token", None)
            .map(|_| ())
    }
}

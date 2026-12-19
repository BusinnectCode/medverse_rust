use crate::client::{query, Http};
use crate::error::Result;
use crate::schemas::{ListBlogRequest, Page, PublishedBlog};
use std::sync::Arc;

#[derive(Clone)]
pub struct BlogResource(pub(crate) Arc<Http>);

impl BlogResource {
    /// Lists published articles.
    pub fn list(&self, o: &ListBlogRequest) -> Result<Page<PublishedBlog>> {
        let q = query(&[
            ("title", o.title.clone()),
            ("category", o.category.clone()),
            ("language", o.language.clone()),
            ("skip", o.skip.map(|v| v.to_string())),
            ("limit", o.limit.map(|v| v.to_string())),
        ]);
        self.0.get(&format!("/api/v1/client/admin/blog/list{q}"))
    }

    /// Reads one published article, or `None` when there is none with this slug.
    pub fn get(&self, slug: &str) -> Result<Option<PublishedBlog>> {
        let q = query(&[("slug", Some(slug.to_string()))]);
        self.0.get(&format!("/api/v1/client/admin/blog{q}"))
    }
}

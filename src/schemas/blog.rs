use serde::Deserialize;

/// A published article, as any reader sees it. `body` is empty in a list.
#[derive(Debug, Clone, Deserialize)]
pub struct PublishedBlog {
    pub id: Option<String>,
    pub title: String,
    pub slug: String,
    pub body: String,
    pub category: String,
    pub summary: String,
    pub cover: Option<String>,
    pub is_featured: bool,
    #[serde(default)]
    pub is_unlisted: bool,
    pub language: Option<String>,
    pub published_at: String,
    pub updated_at: Option<String>,
    #[serde(default)]
    pub vote_count: i64,
    /// `None` when the article is by the platform itself.
    pub author: Option<BlogAuthor>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct BlogAuthor {
    pub username: String,
    pub user_profession: Option<String>,
    pub business_name: Option<String>,
    pub profile_image: Option<String>,
    #[serde(default)]
    pub is_verified: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ListBlogRequest {
    pub title: Option<String>,
    pub category: Option<String>,
    /// A language code such as `EN` or `KO`.
    pub language: Option<String>,
    pub skip: Option<u32>,
    pub limit: Option<u32>,
}

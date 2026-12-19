use serde::Deserialize;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum PostType {
    #[default]
    Text,
    Media,
    Poll,
    Ama,
    Link,
}

impl PostType {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Text => "TEXT",
            Self::Media => "MEDIA",
            Self::Poll => "POLL",
            Self::Ama => "AMA",
            Self::Link => "LINK",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct FilePayload {
    pub filename: String,
    pub bytes: Vec<u8>,
    pub mime_type: Option<String>,
}

/// Only `body` is needed on a comment. A post also needs a `title`.
#[derive(Debug, Clone, Default)]
pub struct CreateMicropostRequest {
    pub body: String,
    pub title: Option<String>,
    pub post_type: PostType,
    pub community_name: Option<String>,
    /// The post this comments on.
    pub parent_micropost_public_id: Option<String>,
    /// The comment this responds to, sent together with the post's id.
    pub parent_micropost_comment_public_id: Option<String>,
    /// Left out, comments are on.
    pub allow_comments: Option<bool>,
    pub is_ai_generated: Option<bool>,
    pub is_promotion: Option<bool>,
    /// Up to three keys from the fixed tag list in the API guide.
    pub tags: Vec<String>,
    /// The address of a `Link` post.
    pub external_link: Option<String>,
    /// Two to six options of a `Poll` post.
    pub poll_options: Vec<String>,
    pub poll_multiple: Option<bool>,
    pub poll_duration_hours: Option<i64>,
    /// RFC 3339 start time of an `Ama` post. Left out, it starts now.
    pub ama_starts_at: Option<String>,
    pub ama_duration_hours: Option<i64>,
    /// The image or video of a `Media` post.
    pub file: Option<FilePayload>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Vote {
    pub user_voted: bool,
}

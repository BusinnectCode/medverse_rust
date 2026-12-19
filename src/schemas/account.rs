use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Me {
    pub username: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Community {
    pub id: Option<String>,
    pub name: String,
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub image: Option<String>,
    /// The profession the community is for, such as PHARMACIST.
    pub profession: Option<String>,
    #[serde(default)]
    pub is_private: bool,
    #[serde(default)]
    pub user_is_owner: bool,
    #[serde(default)]
    pub total_members: i64,
    /// Who may start a post: `MEMBERS`, or `MODERATORS` for the owner and moderators only.
    #[serde(default)]
    pub post_policy: String,
    /// The tags a post may carry there. Empty means every tag.
    #[serde(default)]
    pub allowed_tags: Vec<String>,
    pub created_at: String,
}

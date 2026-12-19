use serde::Deserialize;

/// A public id and a link, the answer to a new post or a sent message.
#[derive(Debug, Clone, Deserialize)]
pub struct Created {
    pub public_id: String,
    pub link: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Page<T> {
    pub list: Vec<T>,
    pub total_list: i64,
    pub total_pages: i64,
}

#[derive(Debug, Clone, Default)]
pub struct PageOptions {
    pub skip: Option<u32>,
    pub limit: Option<u32>,
}

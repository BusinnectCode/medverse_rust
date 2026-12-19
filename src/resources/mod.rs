//! The API calls, one file per resource.

mod account;
mod blog;
mod chat;
mod micropost;
mod webhook;

pub use account::AccountResource;
pub use blog::BlogResource;
pub use chat::ChatResource;
pub use micropost::MicropostResource;
pub use webhook::WebhookResource;

//! Medverse SDK for Rust.

mod client;
mod error;
pub mod resources;
mod schemas;

pub use client::{create_client, MedverseClient, DEFAULT_BASE_URL};
pub use error::{Error, MedverseApiError, Result};
pub use schemas::*;

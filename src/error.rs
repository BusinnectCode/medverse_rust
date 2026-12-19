use std::fmt;

/// Every failure. `Api` carries the HTTP status and the raw response body.
#[derive(Debug)]
pub enum Error {
    Api(MedverseApiError),
    Transport(String),
}

/// A non-success answer, with the HTTP status and the raw response body.
#[derive(Debug, Clone)]
pub struct MedverseApiError {
    pub status: u16,
    /// The server's `detail` text, or a general message when it sent none.
    pub message: String,
    pub body: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Api(e) => write!(f, "medverse: {} {}", e.status, e.message),
            Error::Transport(m) => write!(f, "medverse: {m}"),
        }
    }
}

impl std::error::Error for Error {}

pub type Result<T> = std::result::Result<T, Error>;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum LunaError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Network error: {0}")]
    Http(#[from] reqwest::Error),

    #[error("Serialization error: {0}")]
    Json(#[from] serde_json::Error),

    #[error("Archive error: {0}")]
    Zip(#[from] zip::result::ZipError),

    #[error("Checksum mismatch for {file}: expected {expected}, got {actual}")]
    ChecksumMismatch {
        file: String,
        expected: String,
        actual: String,
    },

    #[error("Authentication error: {0}")]
    Auth(String),

    #[error("Profile error: {0}")]
    Profile(String),

    #[error("Minecraft launch error: {0}")]
    Launch(String),

    #[error("Server error: {0}")]
    Server(String),

    #[error("Incompatible mod or pack: {0}")]
    Incompatible(String),

    #[error("Not found: {0}")]
    NotFound(String),
}

pub type LunaResult<T> = Result<T, LunaError>;

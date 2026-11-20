use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("{0}")]
    Dependency(String),

    #[error("No active or live channel is being buffered. Select a live channel first.")]
    NoActiveBuffer,

    #[error("{0} is offline.")]
    StreamOffline(String),

    #[error("Invalid setting: {0}")]
    InvalidConfig(String),

    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Twitch error: {0}")]
    Twitch(String),

    #[error("{0}")]
    Other(String),
}

impl serde::Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.serialize_str(&self.to_string())
    }
}

use std::{fmt, io};

#[derive(Debug)]
pub enum AppError {
    Message(String),
    Io(io::Error),
    Json(serde_json::Error),
    Network(reqwest::Error),
    Zip(zip::result::ZipError),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Message(s) => write!(f, "{s}"),
            Self::Io(e) => write!(f, "{e}"),
            Self::Json(e) => write!(f, "{e}"),
            Self::Network(e) => write!(f, "{e}"),
            Self::Zip(e) => write!(f, "{e}"),
        }
    }
}
impl std::error::Error for AppError {}
impl From<io::Error> for AppError {
    fn from(e: io::Error) -> Self {
        Self::Io(e)
    }
}
impl From<serde_json::Error> for AppError {
    fn from(e: serde_json::Error) -> Self {
        Self::Json(e)
    }
}
impl From<reqwest::Error> for AppError {
    fn from(e: reqwest::Error) -> Self {
        Self::Network(e)
    }
}
impl From<zip::result::ZipError> for AppError {
    fn from(e: zip::result::ZipError) -> Self {
        Self::Zip(e)
    }
}
pub type Result<T> = std::result::Result<T, AppError>;

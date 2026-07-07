// Path: crates/textureportal_core/src/io/error.rs
// Description: IO error types for texture pipeline.

use std::fmt;

#[derive(Debug)]
pub enum TexturePortalError {
    Io(std::io::Error),
    Image(image::ImageError),
    InvalidInput(String),
    DimensionMismatch(String),
}

impl fmt::Display for TexturePortalError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(err) => write!(f, "io error: {err}"),
            Self::Image(err) => write!(f, "image error: {err}"),
            Self::InvalidInput(msg) => write!(f, "invalid input: {msg}"),
            Self::DimensionMismatch(msg) => write!(f, "dimension mismatch: {msg}"),
        }
    }
}

impl std::error::Error for TexturePortalError {}

impl From<std::io::Error> for TexturePortalError {
    fn from(err: std::io::Error) -> Self {
        Self::Io(err)
    }
}

impl From<image::ImageError> for TexturePortalError {
    fn from(err: image::ImageError) -> Self {
        Self::Image(err)
    }
}

pub type Result<T> = std::result::Result<T, TexturePortalError>;

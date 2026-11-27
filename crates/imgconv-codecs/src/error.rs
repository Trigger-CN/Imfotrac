#[derive(Debug, thiserror::Error)]
pub enum CodecError {
    #[error("{0}")]
    Unsupported(String),
    #[error("{0}")]
    Invalid(String),
    #[error("编码工具不可用：{0}")]
    Unavailable(String),
    #[error("未达到 PNG 质量下限")]
    QualityNotMet,
    #[error("已取消")]
    Cancelled,
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Image(#[from] image::ImageError),
    #[error("编码失败：{0}")]
    Encode(String),
}
pub type Result<T> = std::result::Result<T, CodecError>;

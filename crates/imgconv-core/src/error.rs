#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("{0}")]
    Input(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Codec(#[from] imgconv_codecs::CodecError),
}
pub type Result<T> = std::result::Result<T, Error>;

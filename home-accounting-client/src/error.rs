use std::io;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("IO Error: {0}")]
    IO(#[from] io::Error),
    #[error("Rusqlite Error: {0}")]
    Rusqlite(#[from] rusqlite::Error),
    #[error("DB Path Error: {0}")]
    DbPath(String),
}

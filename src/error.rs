use thiserror::Error;

#[derive(Error, Debug)]
pub enum CliError {
    #[error("Failed to parse output format: {0}")]
    FormatError(String),

    #[error("I/O error occurred")]
    Io(#[from] std::io::Error),
    
    #[error("Syntax highlighting error: {0}")]
    HighlightingError(String),
}

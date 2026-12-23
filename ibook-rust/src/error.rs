
#[derive(Debug, thiserror::Error)]
pub enum IBookError {
    #[error("Configuration error: {0}")]
    Config(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("GLib error: {0}")]
    Glib(#[from] glib::Error),
    #[error("WebKit error: {0}")]
    WebKit(String),
    #[error("Pure kernel error: {0}")]
    PureKernel(String),
}

pub type Result<T> = std::result::Result<T, IBookError>;

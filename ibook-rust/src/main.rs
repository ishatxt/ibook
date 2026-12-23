//! iBook - Rust GTK4 + LibAdwaita + WebKitGTK e-reader skeleton

use crate::app::IBookApplication;
use crate::config::Config;
use crate::error::Result;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::from_default_env())
        .init();

    let config = Config::load()?;
    let app = IBookApplication::new(config)?;
    app.run();
    Ok(())
}

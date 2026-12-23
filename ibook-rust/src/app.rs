use std::sync::Arc;
use gtk::prelude::*;
use gtk::{gio, glib};
use libadwaita::{prelude::*, Application as AdwApplication};

use crate::config::Config;
use crate::book::Library;
use crate::error::Result;
use crate::ui::MainWindow;

pub struct IBookApplication {
    app: AdwApplication,
    config: Config,
    library: Arc<tokio::sync::Mutex<Library>>,
}

impl IBookApplication {
    pub fn new(config: Config) -> Result<Self> {
        let app = AdwApplication::builder()
            .application_id("com.github.ishatxt.ibook")
            .flags(gio::ApplicationFlags::HANDLES_OPEN)
            .build();

        let library = Arc::new(tokio::sync::Mutex::new(Library::empty()));

        Ok(Self { app, config, library })
    }

    pub fn run(&self) {
        let app = self.app.clone();
        let library = self.library.clone();
        let config = self.config.clone();

        app.connect_activate(move |app| {
            let library_for_async = library.clone();
            let config_for_async = config.clone();
            
            glib::spawn_future_local(async move {
                if let Ok(lib) = Library::new(config_for_async.config_dir.clone()).await {
                    *library_for_async.lock().await = lib;
                }
            });

            let window = MainWindow::new(app, config, library);
            window.present();
        });

        app.connect_open(move |_app, files, _hint| {
            for file in files {
                if let Some(path) = file.path() {
                    tracing::info!("Open requested: {:?}", path);
                }
            }
        });

        app.run();
    }
}

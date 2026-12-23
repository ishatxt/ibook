use std::sync::Arc;
use gtk::prelude::*;
use gtk::{Box as GtkBox, Orientation, ScrolledWindow, ListView, SingleSelection, SignalListItemFactory, Label};
use libadwaita::{prelude::*, Application, Window as AdwWindow, HeaderBar, NavigationView, NavigationPage};

use crate::config::Config;
use crate::book::Library;
use crate::error::Result;

pub struct MainWindow {
    window: AdwWindow,
    nav_view: NavigationView,
    library_page: NavigationPage,
    reader_page: Option<NavigationPage>,
}

impl MainWindow {
    pub fn new(
        app: &Application,
        config: Config,
        library: Arc<tokio::sync::Mutex<Library>>,
    ) -> Self {
        let window = AdwWindow::new(app);
        window.set_title(Some("iBook"));
        window.set_default_size(config.window_width, config.window_height);
        if config.maximized {
            window.maximize();
        }

        let header = HeaderBar::new();
        window.set_titlebar(Some(&header));

        let nav_view = NavigationView::new();
        window.set_content(Some(&nav_view));

        let library_page = Self::create_library_page(library);
        nav_view.push(&library_page);

        Self { window, nav_view, library_page, reader_page: None }
    }

    fn create_library_page(library: Arc<tokio::sync::Mutex<Library>>) -> NavigationPage {
        let page = NavigationPage::new();
        page.set_title("Library");

        let vbox = GtkBox::new(Orientation::Vertical, 0);
        
        let toolbar = GtkBox::new(Orientation::Horizontal, 6);
        toolbar.set_margin_top(6);
        toolbar.set_margin_bottom(6);
        toolbar.set_margin_start(12);
        toolbar.set_margin_end(12);
        
        let add_btn = gtk::Button::with_label("Add Book");
        add_btn.connect_clicked({
            let _library = library.clone();
            move |_| { tracing::info!("Add book clicked"); }
        });
        toolbar.append(&add_btn);
        vbox.append(&toolbar);

        let selection = SingleSelection::new();
        let factory = SignalListItemFactory::new();
        factory.connect_setup(|_, item| {
            let label = Label::new(None);
            label.set_xalign(0.0);
            label.set_margin_top(12);
            label.set_margin_bottom(12);
            label.set_margin_start(12);
            label.set_margin_end(12);
            item.set_child(Some(&label));
        });
        factory.connect_bind(|_, item| {
            let label = item.child().unwrap().downcast::<Label>().unwrap();
            label.set_label("Book Title");
        });

        let list_view = ListView::new(Some(selection), Some(factory));
        let scrolled = ScrolledWindow::new();
        scrolled.set_child(Some(&list_view));
        scrolled.set_vexpand(true);
        vbox.append(&scrolled);

        page.set_child(Some(&vbox));
        page
    }

    pub fn present(&self) { self.window.present(); }
}

mod art;
mod mpris;
mod overlay;
mod style;
mod watcher;

use gtk::{glib, prelude::*};

const APP_ID: &str = "org.codeberg.edryal.spoverlay";

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder().application_id(APP_ID).build();

    app.connect_startup(|_| style::load());
    app.connect_activate(|app| {
        let overlay = overlay::Overlay::new(app);
        overlay.present();
        watcher::start(overlay);
    });

    app.run()
}

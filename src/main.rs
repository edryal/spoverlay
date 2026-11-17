mod art;
mod config;
mod mpris;
mod overlay;
mod player;
mod reload;
mod settings;
mod state;
mod style;
mod tray;

use gtk::{glib, prelude::*};

const APP_ID: &str = "org.codeberg.edryal.spoverlay";

fn main() -> glib::ExitCode {
    let app = gtk::Application::builder().application_id(APP_ID).build();

    app.connect_startup(|_| style::load());
    app.connect_activate(|app| {
        if !app.windows().is_empty() {
            return;
        }

        let state = state::State::new(app);
        reload::start(state.clone());
        player::start(state.clone());
        tray::start(app.clone(), state);
    });

    app.run()
}

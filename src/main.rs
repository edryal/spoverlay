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

use std::{cell::OnceCell, rc::Rc};

use gtk::{gio, glib, prelude::*};

const APP_ID: &str = "org.codeberg.edryal.spoverlay";

/// - `spoverlay`           starts it
/// - `spoverlay --toggle`  shows or hides the overlay of the running one
fn main() -> glib::ExitCode {
    let app = gtk::Application::builder()
        .application_id(APP_ID)
        .flags(gio::ApplicationFlags::HANDLES_COMMAND_LINE)
        .build();

    app.add_main_option(
        "toggle",
        glib::Char::from(b't'),
        glib::OptionFlags::NONE,
        glib::OptionArg::None,
        "Show or hide the overlay",
        None,
    );

    let remote = Rc::new(OnceCell::new());

    app.connect_startup(glib::clone!(
        #[strong]
        remote,
        move |app| {
            style::load();

            let state = state::State::new(app);
            reload::start(state.clone());
            player::start(state.clone());

            let _ = remote.set(tray::start(app.clone(), state));
        }
    ));

    app.connect_command_line(move |_, command| {
        if command.is_remote()
            && command.options_dict().contains("toggle")
            && let Some(remote) = remote.get()
        {
            remote.toggle();
        }

        glib::ExitCode::SUCCESS
    });

    app.run()
}

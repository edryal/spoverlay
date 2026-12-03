mod art;
mod config;
mod mover;
mod mpris;
mod overlay;
mod placement;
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
/// - `spoverlay --move`    lets you move the overlay with the mouse or keyboard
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

    app.add_main_option(
        "move",
        glib::Char::from(b'm'),
        glib::OptionFlags::NONE,
        glib::OptionArg::None,
        "Move the overlay with the mouse or keyboard",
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

            let mover = mover::Mover::new(app, state.clone());
            let _ = remote.set(tray::start(app.clone(), state, mover));
        }
    ));

    app.connect_command_line(move |_, command| {
        let options = command.options_dict();

        if let Some(remote) = remote.get() {
            if options.contains("move") {
                remote.move_overlay();
            } else if command.is_remote() && options.contains("toggle") {
                remote.toggle();
            }
        }

        glib::ExitCode::SUCCESS
    });

    app.run()
}

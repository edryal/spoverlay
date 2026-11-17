use std::{fs, time::Duration};

use gtk::{gio, glib, prelude::*};

use crate::{
    config::{self, Config},
    state::State,
};

const DEBOUNCE: Duration = Duration::from_millis(100);

pub fn start(state: State) {
    let monitor = match watch_config_dir() {
        Ok(monitor) => monitor,
        Err(e) => {
            eprintln!("config hot reload disabled: {e:#}");
            return;
        }
    };

    let (sender, receiver) = async_channel::unbounded();
    monitor.connect_changed(move |_, _, _, _| {
        let _ = sender.try_send(());
    });

    glib::spawn_future_local(async move {
        let _keep_alive = monitor;

        while receiver.recv().await.is_ok() {
            glib::timeout_future(DEBOUNCE).await;
            while receiver.try_recv().is_ok() {}

            match Config::load() {
                Ok(new) => state.reload_config(new),
                Err(e) => eprintln!("config reload failed, keeping current config: {e:#}"),
            }
        }
    });
}

fn watch_config_dir() -> anyhow::Result<gio::FileMonitor> {
    let dir = config::dir()?;
    fs::create_dir_all(&dir)?;
    let monitor = gio::File::for_path(dir)
        .monitor_directory(gio::FileMonitorFlags::NONE, gio::Cancellable::NONE)?;
    Ok(monitor)
}

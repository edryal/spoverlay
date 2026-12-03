use gtk::{gdk, gio, glib, prelude::*};
use ksni::{
    MenuItem, TrayMethods,
    menu::{CheckmarkItem, StandardItem},
};

use crate::{config, mover::Mover, settings, state::State};

#[derive(Clone, Copy)]
enum Event {
    SetEnabled(bool),
    Toggle,
    Move,
    Customize,
    EditConfig,
    Quit,
}

struct Tray {
    enabled: bool,
    events: async_channel::Sender<Event>,
    icon: ksni::Icon,
}

impl Tray {
    fn toggle(&mut self) {
        self.enabled = !self.enabled;
        let _ = self.events.try_send(Event::SetEnabled(self.enabled));
    }

    fn action(label: &str, icon_name: &str, event: Event) -> MenuItem<Self> {
        StandardItem {
            label: String::from(label),
            icon_name: String::from(icon_name),
            activate: Box::new(move |tray: &mut Self| {
                let _ = tray.events.try_send(event);
            }),
            ..Default::default()
        }
        .into()
    }
}

impl ksni::Tray for Tray {
    fn id(&self) -> String {
        "spoverlay".into()
    }

    fn title(&self) -> String {
        "Spoverlay".into()
    }

    fn icon_pixmap(&self) -> Vec<ksni::Icon> {
        vec![self.icon.clone()]
    }

    fn activate(&mut self, _x: i32, _y: i32) {
        self.toggle();
    }

    fn menu(&self) -> Vec<MenuItem<Self>> {
        vec![
            MenuItem::Checkmark(CheckmarkItem {
                label: String::from("Show overlay"),
                checked: self.enabled,
                activate: Box::new(Self::toggle),
                ..Default::default()
            }),
            MenuItem::Separator,
            Self::action("Move overlay", "transform-move", Event::Move),
            Self::action("Customize...", "configure", Event::Customize),
            Self::action("Edit config...", "document-edit", Event::EditConfig),
            MenuItem::Separator,
            Self::action("Quit", "application-exit", Event::Quit),
        ]
    }
}

/// Lets other parts of the app do what the tray does.
pub struct Remote(async_channel::Sender<Event>);

impl Remote {
    pub fn toggle(&self) {
        let _ = self.0.try_send(Event::Toggle);
    }

    pub fn move_overlay(&self) {
        let _ = self.0.try_send(Event::Move);
    }
}

pub fn start(app: gtk::Application, state: State, mover: Mover) -> Remote {
    let (sender, receiver) = async_channel::unbounded();
    let remote = Remote(sender.clone());

    glib::spawn_future_local(async move {
        let tray = Tray {
            enabled: state.overlay.is_enabled(),
            events: sender,
            icon: load_icon(),
        };

        // without a tray the events still have to be handled, `--toggle` uses them too
        let handle = match tray.spawn().await {
            Ok(handle) => Some(handle),
            Err(e) => {
                eprintln!("tray icon unavailable: {e}");
                None
            }
        };

        let settings_window = glib::WeakRef::<gtk::ApplicationWindow>::new();

        while let Ok(event) = receiver.recv().await {
            match event {
                Event::SetEnabled(enabled) => state.overlay.set_enabled(enabled),
                Event::Toggle => {
                    let enabled = !state.overlay.is_enabled();
                    state.overlay.set_enabled(enabled);

                    if let Some(handle) = &handle {
                        handle.update(|tray| tray.enabled = enabled).await;
                    }
                }
                Event::Move => mover.start(),
                Event::Customize => settings::present(&app, &state, &mover, &settings_window),
                Event::EditConfig => {
                    if let Err(e) = edit_config(&state).await {
                        eprintln!("edit config: {e:#}");
                    }
                }
                Event::Quit => app.quit(),
            }
        }
    });

    remote
}

async fn edit_config(state: &State) -> anyhow::Result<()> {
    let path = config::toml_file()?;
    if !path.exists() {
        state.config.borrow().save()?;
    }

    let file = gio::File::for_path(&path);
    let launcher = gtk::FileLauncher::new(Some(&file));
    launcher.launch_future(None::<&gtk::Window>).await?;
    Ok(())
}

fn load_icon() -> ksni::Icon {
    let png = glib::Bytes::from_static(include_bytes!("../assets/tray-icon.png"));
    let texture = gdk::Texture::from_bytes(&png).expect("embedded tray icon is a valid PNG");

    let mut downloader = gdk::TextureDownloader::new(&texture);
    downloader.set_format(gdk::MemoryFormat::A8r8g8b8);
    let (pixels, _stride) = downloader.download_bytes();

    ksni::Icon {
        width: texture.width(),
        height: texture.height(),
        data: pixels.to_vec(),
    }
}

use gtk::{gdk, glib, prelude::*};
use ksni::{
    MenuItem, TrayMethods,
    menu::{CheckmarkItem, StandardItem},
};

use crate::overlay::Overlay;

enum Event {
    SetEnabled(bool),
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
            CheckmarkItem {
                label: "Show overlay".into(),
                checked: self.enabled,
                activate: Box::new(Self::toggle),
                ..Default::default()
            }
            .into(),
            MenuItem::Separator,
            StandardItem {
                label: "Quit".into(),
                icon_name: "application-exit".into(),
                activate: Box::new(|tray: &mut Self| {
                    let _ = tray.events.try_send(Event::Quit);
                }),
                ..Default::default()
            }
            .into(),
        ]
    }
}

pub fn start(app: gtk::Application, overlay: Overlay) {
    let (sender, receiver) = async_channel::unbounded();

    glib::spawn_future_local(async move {
        let tray = Tray {
            enabled: true,
            events: sender,
            icon: load_icon(),
        };

        let _handle = match tray.spawn().await {
            Ok(handle) => handle,
            Err(e) => {
                eprintln!("tray icon unavailable: {e}");
                return;
            }
        };

        while let Ok(event) = receiver.recv().await {
            match event {
                Event::SetEnabled(enabled) => overlay.set_enabled(enabled),
                Event::Quit => app.quit(),
            }
        }
    });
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

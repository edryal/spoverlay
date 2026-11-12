use std::{cell::Cell, rc::Rc};

use gtk::{gdk, prelude::*};
use gtk4_layer_shell::{Edge, Layer, LayerShell};

use crate::mpris::Track;

const ART_SIZE: i32 = 64;
const PLACEHOLDER_ICON: &str = "audio-x-generic";

#[derive(Clone)]
pub struct Overlay {
    window: gtk::ApplicationWindow,
    title: gtk::Label,
    artist: gtk::Label,
    progress: gtk::ProgressBar,
    art: gtk::Image,
    enabled: Rc<Cell<bool>>,
    playing: Rc<Cell<bool>>,
}

impl Overlay {
    pub fn new(app: &gtk::Application) -> Self {
        let title = label("title");
        let artist = label("artist");

        let progress = gtk::ProgressBar::builder()
            .name("progress")
            .vexpand(true)
            .valign(gtk::Align::End)
            .build();
        let info_box = gtk::Box::builder()
            .name("info_box")
            .orientation(gtk::Orientation::Vertical)
            .spacing(2)
            .hexpand(true)
            .build();
        info_box.append(&title);
        info_box.append(&artist);
        info_box.append(&progress);

        let art = gtk::Image::builder()
            .name("art")
            .icon_name(PLACEHOLDER_ICON)
            .pixel_size(ART_SIZE)
            .overflow(gtk::Overflow::Hidden)
            .build();
        let song_box = gtk::Box::builder()
            .name("song_box")
            .orientation(gtk::Orientation::Horizontal)
            .spacing(4)
            .build();
        song_box.append(&art);
        song_box.append(&info_box);

        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .title("Spoverlay")
            .default_width(300)
            .resizable(false)
            .child(&song_box)
            .build();
        setup_layer_shell(&window);

        Self {
            window,
            title,
            artist,
            progress,
            art,
            enabled: Rc::new(Cell::new(true)),
            playing: Rc::new(Cell::new(false)),
        }
    }

    pub fn set_enabled(&self, enabled: bool) {
        self.enabled.set(enabled);
        self.update_visibility();
    }

    pub fn set_playing(&self, playing: bool) {
        self.playing.set(playing);
        self.update_visibility();
    }

    fn update_visibility(&self) {
        self.window
            .set_visible(self.enabled.get() && self.playing.get());
    }

    pub fn show_track(&self, track: &Track) {
        self.title.set_label(&track.title);
        self.artist.set_label(&track.artist);
    }

    pub fn set_progress(&self, fraction: f64) {
        self.progress.set_fraction(fraction.clamp(0.0, 1.0));
    }

    pub fn set_art(&self, texture: Option<&gdk::Texture>) {
        match texture {
            Some(t) => self.art.set_paintable(Some(t)),
            None => self.art.set_icon_name(Some(PLACEHOLDER_ICON)),
        }
    }
}

fn label(name: &str) -> gtk::Label {
    gtk::Label::builder()
        .name(name)
        .xalign(0.0)
        .ellipsize(gtk::pango::EllipsizeMode::End)
        .build()
}

fn setup_layer_shell(window: &gtk::ApplicationWindow) {
    window.init_layer_shell();
    window.set_namespace(Some("spoverlay"));
    window.set_layer(Layer::Overlay);
    window.auto_exclusive_zone_enable();

    let anchors = [
        (Edge::Top, true, 5),
        (Edge::Right, true, 12),
        (Edge::Left, false, 0),
        (Edge::Bottom, false, 0),
    ];
    for (edge, anchored, margin) in anchors {
        window.set_anchor(edge, anchored);
        window.set_margin(edge, margin);
    }
}

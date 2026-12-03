use std::{cell::Cell, rc::Rc};

use gtk::{gdk, prelude::*};
use gtk4_layer_shell::{Edge, Layer, LayerShell};

use crate::{
    config::{Corner, OverlayConfig},
    mpris::Track,
    placement::{Placement, Size},
    style,
};

const PLACEHOLDER_ICON: &str = "audio-x-generic";

#[derive(Clone)]
pub struct Overlay {
    window: gtk::ApplicationWindow,
    title: gtk::Label,
    artist: gtk::Label,
    progress: gtk::ProgressBar,
    time: gtk::Label,
    art: gtk::Image,
    enabled: Rc<Cell<bool>>,
    playing: Rc<Cell<bool>>,
    click_through: Rc<Cell<bool>>,
    moving: Rc<Cell<bool>>,
    placeholder: Rc<Cell<bool>>,
    placed: Rc<Cell<Option<Placement>>>,
    css: gtk::CssProvider,
}

impl Overlay {
    pub fn new(app: &gtk::Application) -> Self {
        let title = label("title");
        let artist = label("artist");

        let progress = gtk::ProgressBar::builder()
            .name("progress")
            .hexpand(true)
            .valign(gtk::Align::Center)
            .build();

        let time = gtk::Label::builder().name("time").build();
        let progress_row = gtk::Box::builder()
            .name("progress_row")
            .orientation(gtk::Orientation::Horizontal)
            .spacing(6)
            .vexpand(true)
            .valign(gtk::Align::End)
            .build();
        progress_row.append(&progress);
        progress_row.append(&time);
        let info_box = gtk::Box::builder()
            .name("info_box")
            .orientation(gtk::Orientation::Vertical)
            .spacing(2)
            .hexpand(true)
            .build();
        info_box.append(&title);
        info_box.append(&artist);
        info_box.append(&progress_row);

        let art = gtk::Image::builder()
            .name("art")
            .icon_name(PLACEHOLDER_ICON)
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
            .name("overlay")
            .title("Spoverlay")
            .resizable(false)
            .child(&song_box)
            .build();
        setup_layer_shell(&window);

        let css = gtk::CssProvider::new();
        gtk::style_context_add_provider_for_display(
            &WidgetExt::display(&window),
            &css,
            style::CONFIG_PRIORITY,
        );

        let overlay = Self {
            window,
            title,
            artist,
            progress,
            time,
            art,
            enabled: Rc::new(Cell::new(true)),
            playing: Rc::new(Cell::new(false)),
            click_through: Rc::new(Cell::new(false)),
            moving: Rc::new(Cell::new(false)),
            placeholder: Rc::new(Cell::new(false)),
            placed: Rc::default(),
            css,
        };

        let this = overlay.clone();
        overlay
            .window
            .connect_map(move |_| this.update_input_region());

        overlay
    }

    pub fn apply(&self, cfg: &OverlayConfig) {
        self.window.set_default_width(cfg.width);
        self.art.set_pixel_size(cfg.art_size);
        self.click_through.set(cfg.click_through);
        self.time.set_visible(cfg.show_time);
        self.update_input_region();
        self.apply_css(cfg);

        // the mover places it while it's being moved
        if !self.moving.get() {
            self.place(Placement::from_config(cfg));
        }
    }

    fn apply_css(&self, cfg: &OverlayConfig) {
        let OverlayConfig {
            background_opacity,
            border_radius,
            art_radius,
            ..
        } = cfg;

        let css = format!(
            ":root {{
            --background-opacity: {background_opacity};
            --border-radius: {border_radius}px;
            --art-radius: {art_radius}px;
        }}"
        );
        self.css.load_from_string(&css);
    }

    pub fn place(&self, placement: Placement) {
        if self.placed.replace(Some(placement)) == Some(placement) {
            return;
        }

        let (vertical_edge, horizontal_edge) = match placement.corner {
            Corner::TopLeft => (Edge::Top, Edge::Left),
            Corner::TopRight => (Edge::Top, Edge::Right),
            Corner::BottomLeft => (Edge::Bottom, Edge::Left),
            Corner::BottomRight => (Edge::Bottom, Edge::Right),
        };

        for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
            let anchored = edge == vertical_edge || edge == horizontal_edge;
            self.window.set_anchor(edge, anchored);
            self.window.set_margin(edge, 0);
        }

        self.window.set_margin(vertical_edge, placement.margin_y);
        self.window.set_margin(horizontal_edge, placement.margin_x);
    }

    pub fn size(&self) -> Size {
        Size {
            width: self.window.width(),
            height: self.window.height(),
        }
    }

    pub fn monitor(&self) -> Option<gdk::Monitor> {
        let surface = NativeExt::surface(&self.window)?;
        WidgetExt::display(&self.window).monitor_at_surface(&surface)
    }

    /// Always shown while it's being moved, and the input goes to the window behind it.
    pub fn set_moving(&self, moving: bool) {
        self.moving.set(moving);

        if moving {
            self.window.add_css_class("moving");
        } else {
            self.window.remove_css_class("moving");
        }

        if moving && self.title.label().is_empty() {
            self.title.set_label("Nothing playing");
            self.placeholder.set(true);
        } else if !moving && self.placeholder.take() {
            self.title.set_label("");
        }

        self.update_input_region();
        self.update_visibility();
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled.get()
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
        let shown = self.moving.get() || (self.enabled.get() && self.playing.get());
        self.window.set_visible(shown);
    }

    pub fn show_track(&self, track: &Track) {
        self.placeholder.set(false);
        self.title.set_label(&track.title);
        self.artist.set_label(&track.artist);
    }

    pub fn set_progress(&self, position_ms: u32, length_ms: u32) {
        let position_ms = position_ms.min(length_ms);
        let fraction = if length_ms == 0 {
            0.0
        } else {
            f64::from(position_ms) / f64::from(length_ms)
        };
        self.progress.set_fraction(fraction);

        let text = format!("{} / {}", format_time(position_ms), format_time(length_ms));
        if self.time.label() != text {
            self.time.set_label(&text);
        }
    }

    pub fn art_pixels(&self) -> i32 {
        self.art.pixel_size() * self.window.scale_factor()
    }

    pub fn set_art(&self, texture: Option<&gdk::Texture>) {
        match texture {
            Some(t) => self.art.set_paintable(Some(t)),
            None => self.art.set_icon_name(Some(PLACEHOLDER_ICON)),
        }
    }

    fn update_input_region(&self) {
        let Some(surface) = NativeExt::surface(&self.window) else {
            return;
        };

        if self.click_through.get() || self.moving.get() {
            surface.set_input_region(Some(&gtk::cairo::Region::create()));
        } else {
            surface.set_input_region(None);
        }
    }
}

// `m:ss`, or `h:mm:ss` for things longer than an hour (podcasts)
fn format_time(ms: u32) -> String {
    let total = ms / 1000;
    let (hours, minutes, seconds) = (total / 3600, total / 60 % 60, total % 60);
    if hours > 0 {
        format!("{hours}:{minutes:02}:{seconds:02}")
    } else {
        format!("{minutes}:{seconds:02}")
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
}

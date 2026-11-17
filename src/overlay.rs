use std::{cell::Cell, rc::Rc};

use gtk::{gdk, prelude::*};
use gtk4_layer_shell::{Edge, Layer, LayerShell};

use crate::{
    config::{Corner, OverlayConfig},
    mpris::Track,
    style,
};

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
    click_through: Rc<Cell<bool>>,
    css: gtk::CssProvider,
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
            art,
            enabled: Rc::new(Cell::new(true)),
            playing: Rc::new(Cell::new(false)),
            click_through: Rc::new(Cell::new(false)),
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
        self.update_input_region();
        self.apply_position(cfg);
        self.apply_css(cfg);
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

    fn apply_position(&self, cfg: &OverlayConfig) {
        let (vertical_edge, horizontal_edge) = match cfg.corner {
            Corner::TopLeft => (Edge::Top, Edge::Left),
            Corner::TopRight => (Edge::Top, Edge::Right),
            Corner::BottomLeft => (Edge::Bottom, Edge::Left),
            Corner::BottomRight => (Edge::Bottom, Edge::Right),
        };

        for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
            let anchored = edge == vertical_edge || edge == horizontal_edge;
            self.window.set_anchor(edge, anchored);
        }

        self.window.set_margin(vertical_edge, cfg.margin_y);
        self.window.set_margin(horizontal_edge, cfg.margin_x);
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

        if self.click_through.get() {
            surface.set_input_region(Some(&gtk::cairo::Region::create()));
        } else {
            surface.set_input_region(None);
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
}

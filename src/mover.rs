use std::{cell::RefCell, rc::Rc};

use gtk::{gdk, glib, prelude::*};
use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};

use crate::{
    placement::{Placement, Size},
    state::State,
};

const STEP: i32 = 10;
const BIG_STEP: i32 = STEP * 5;
const SNAP_DISTANCE: i32 = 16;

#[derive(Clone)]
pub struct Mover {
    state: State,
    window: gtk::ApplicationWindow,
    snap_state: gtk::Label,
    session: Rc<RefCell<Option<Session>>>,
}

#[derive(Clone, Copy)]
struct Session {
    original: Placement,
    current: Placement,
    drag_start: Option<Placement>,
    snap: bool,
}

impl Mover {
    pub fn new(app: &gtk::Application, state: State) -> Self {
        let (hint, snap_state) = hint();

        let window = gtk::ApplicationWindow::builder()
            .application(app)
            .name("mover")
            .title("Spoverlay")
            .child(&hint)
            .build();

        window.init_layer_shell();
        window.set_namespace(Some("spoverlay-move"));
        // below the overlay, which is on the overlay layer
        window.set_layer(Layer::Top);
        window.set_keyboard_mode(KeyboardMode::Exclusive);
        for edge in [Edge::Top, Edge::Bottom, Edge::Left, Edge::Right] {
            window.set_anchor(edge, true);
        }

        let mover = Self {
            state,
            window,
            snap_state,
            session: Rc::default(),
        };

        mover.connect_drag();
        mover.connect_keys();

        mover
    }

    pub fn start(&self) {
        if self.session.borrow().is_some() {
            return;
        }

        let (placement, snap) = {
            let config = self.state.config.borrow();
            (
                Placement::from_config(&config.overlay),
                config.overlay.snap_to_edges,
            )
        };

        self.session.replace(Some(Session {
            original: placement,
            current: placement,
            drag_start: None,
            snap,
        }));

        let overlay = &self.state.overlay;
        overlay.set_moving(true);
        self.window.set_monitor(overlay.monitor().as_ref());

        self.show_snap(snap);
        self.window.present();
    }

    fn finish(&self, save: bool) {
        let Some(session) = self.session.take() else {
            return;
        };

        self.window.set_visible(false);
        self.state.overlay.set_moving(false);

        if !save {
            return self.state.overlay.place(session.original);
        }

        let mut config = self.state.config.borrow().clone();
        session.current.write_to(&mut config.overlay);
        config.overlay.snap_to_edges = session.snap;

        if let Err(e) = self.state.save_config(config) {
            eprintln!("could not save the position: {e:#}");
        }
    }

    fn session(&self) -> Option<Session> {
        *self.session.borrow()
    }

    fn update(&self, change: impl FnOnce(&mut Session)) {
        if let Some(session) = self.session.borrow_mut().as_mut() {
            change(session);
        }
    }

    fn connect_drag(&self) {
        let drag = gtk::GestureDrag::new();

        let mover = self.clone();
        drag.connect_drag_begin(move |_, _, _| {
            mover.update(|session| session.drag_start = Some(session.current));
        });

        let mover = self.clone();
        drag.connect_drag_update(move |_, dx, dy| {
            if let Some(start) = mover.session().and_then(|session| session.drag_start) {
                // whole pixels are enough to place a window
                #[allow(clippy::cast_possible_truncation)]
                mover.move_from(start, dx.round() as i32, dy.round() as i32, true);
            }
        });

        let mover = self.clone();
        drag.connect_drag_end(move |_, _, _| {
            mover.update(|session| session.drag_start = None);
        });

        self.window.add_controller(drag);
    }

    fn connect_keys(&self) {
        let keys = gtk::EventControllerKey::new();

        let mover = self.clone();
        keys.connect_key_pressed(move |_, key, _, modifiers| {
            mover.on_key(key, modifiers);
            glib::Propagation::Stop
        });

        self.window.add_controller(keys);
    }

    fn on_key(&self, key: gdk::Key, modifiers: gdk::ModifierType) {
        let step = if modifiers.contains(gdk::ModifierType::SHIFT_MASK) {
            BIG_STEP
        } else if modifiers.contains(gdk::ModifierType::CONTROL_MASK) {
            1
        } else {
            STEP
        };

        let (dx, dy) = match key.to_lower() {
            gdk::Key::Left | gdk::Key::h => (-step, 0),
            gdk::Key::Right | gdk::Key::l => (step, 0),
            gdk::Key::Up | gdk::Key::k => (0, -step),
            gdk::Key::Down | gdk::Key::j => (0, step),

            gdk::Key::s => return self.toggle_snap(),
            gdk::Key::Return | gdk::Key::KP_Enter => return self.finish(true),
            gdk::Key::Escape => return self.finish(false),

            _ => return,
        };

        if let Some(session) = self.session() {
            // keys move exactly, snapping would pull it back to the gap every step
            self.move_from(session.current, dx, dy, false);
        }
    }

    fn move_from(&self, from: Placement, dx: i32, dy: i32, snap: bool) {
        let Some(session) = self.session() else {
            return;
        };

        let screen = Size {
            width: self.window.width(),
            height: self.window.height(),
        };

        let mut placement = from.moved(dx, dy, screen, self.state.overlay.size());

        if snap && session.snap {
            let config = self.state.config.borrow();
            placement = placement.snapped(
                config.overlay.snap_gap_x,
                config.overlay.snap_gap_y,
                SNAP_DISTANCE,
            );
        }

        if placement != session.current {
            self.update(|session| session.current = placement);
            self.state.overlay.place(placement);
        }
    }

    fn toggle_snap(&self) {
        self.update(|session| session.snap = !session.snap);

        if let Some(session) = self.session() {
            self.show_snap(session.snap);
        }
    }

    fn show_snap(&self, snap: bool) {
        self.snap_state.set_label(if snap { "On" } else { "Off" });

        if snap {
            self.snap_state.add_css_class("on");
        } else {
            self.snap_state.remove_css_class("on");
        }
    }
}

/// A card with the keys, and the label that shows whether snapping is on.
fn hint() -> (gtk::Box, gtk::Label) {
    // as wide as "Off", so switching doesn't resize the card
    let snap_state = gtk::Label::builder()
        .width_chars(3)
        .css_classes(["state"])
        .halign(gtk::Align::Start)
        .build();

    let rows: [(&[&str], String); 6] = [
        (&["Drag"], "Move with the mouse".to_owned()),
        (&["←", "↓", "↑", "→"], format!("Move by {STEP} px")),
        (&["h", "j", "k", "l"], format!("Move by {STEP} px")),
        (&["Shift"], format!("Move by {BIG_STEP} px")),
        (&["Ctrl"], "Move by 1 px".to_owned()),
        (&["S"], "Snap to edges".to_owned()),
    ];

    let grid = gtk::Grid::builder()
        .row_spacing(8)
        .column_spacing(16)
        .build();

    for (row, (keys, action)) in (0..).zip(rows) {
        let action = gtk::Label::builder()
            .label(action)
            .halign(gtk::Align::Start)
            .css_classes(["action"])
            .build();

        grid.attach(&keycaps(keys), 0, row, 1, 1);
        grid.attach(&action, 1, row, 1, 1);
    }
    grid.attach(&snap_state, 2, 5, 1, 1);

    let footer = gtk::Box::builder()
        .spacing(16)
        .halign(gtk::Align::Center)
        .css_classes(["footer"])
        .build();

    for (key, action) in [("Enter", "Save"), ("Esc", "Cancel")] {
        let action = gtk::Label::builder()
            .label(action)
            .css_classes(["action"])
            .build();

        let pair = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        pair.append(&keycaps(&[key]));
        pair.append(&action);
        footer.append(&pair);
    }

    let title = gtk::Label::builder()
        .label("Move overlay")
        .css_classes(["title"])
        .build();

    let card = gtk::Box::builder()
        .name("move_hint")
        .orientation(gtk::Orientation::Vertical)
        .spacing(14)
        .halign(gtk::Align::Center)
        .valign(gtk::Align::Center)
        .build();

    card.append(&title);
    card.append(&grid);
    card.append(&footer);

    (card, snap_state)
}

fn keycaps(keys: &[&str]) -> gtk::Box {
    let keycaps = gtk::Box::new(gtk::Orientation::Horizontal, 4);

    for key in keys {
        let keycap = gtk::Label::builder()
            .label(*key)
            .css_classes(["key"])
            .build();

        keycaps.append(&keycap);
    }

    keycaps
}

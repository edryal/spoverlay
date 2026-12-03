use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

use gtk::{glib, prelude::*};

use crate::{
    config::{Config, Corner, limits},
    mover::Mover,
    state::State,
};

pub fn present(
    app: &gtk::Application,
    state: &State,
    mover: &Mover,
    open: &glib::WeakRef<gtk::ApplicationWindow>,
) {
    if let Some(window) = open.upgrade() {
        window.present();
        return;
    }

    let window = build(app, state, mover);
    open.set(Some(&window));
    window.present();
}

fn build(app: &gtk::Application, state: &State, mover: &Mover) -> gtk::ApplicationWindow {
    let original = Rc::new(RefCell::new(state.config.borrow().clone()));
    let saved = Rc::new(Cell::new(false));

    let form_holder = gtk::Box::new(gtk::Orientation::Vertical, 0);
    refresh_form(&form_holder, state);

    let reset = gtk::Button::with_label("Reset to defaults");
    let move_overlay = gtk::Button::with_label("Move with mouse...");
    let cancel = gtk::Button::with_label("Cancel");
    let save = gtk::Button::with_label("Save");

    let mover = mover.clone();
    move_overlay.connect_clicked(move |_| mover.start());

    let spacer = gtk::Box::builder().hexpand(true).build();
    let buttons = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    buttons.append(&reset);
    buttons.append(&move_overlay);
    buttons.append(&spacer);
    buttons.append(&cancel);
    buttons.append(&save);

    let content = gtk::Box::builder()
        .orientation(gtk::Orientation::Vertical)
        .spacing(18)
        .margin_top(18)
        .margin_bottom(18)
        .margin_start(18)
        .margin_end(18)
        .build();
    content.append(&form_holder);
    content.append(&buttons);

    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .title("Spoverlay settings")
        .resizable(false)
        .child(&content)
        .build();

    reset.connect_clicked(glib::clone!(
        #[strong]
        state,
        #[weak]
        form_holder,
        move |_| {
            state.set_config(Config::default());
            refresh_form(&form_holder, &state);
        }
    ));

    // in case config.toml was edited by hand and the configure window is open
    // just show the new values from the newly written config file and
    // pressing cancel would fallback to the new values no the ones before the file write
    state.set_on_reload(Some(Box::new(glib::clone!(
        #[strong]
        original,
        #[weak]
        form_holder,
        move |state: &State| {
            original.replace(state.config.borrow().clone());
            refresh_form(&form_holder, state);
        }
    ))));

    cancel.connect_clicked(glib::clone!(
        #[weak]
        window,
        move |_| window.close()
    ));

    save.connect_clicked(glib::clone!(
        #[strong]
        state,
        #[strong]
        saved,
        #[weak]
        window,
        move |_| {
            if let Err(e) = state.config.borrow().save() {
                eprintln!("settings: failed to save config: {e:#}");
                return;
            }
            saved.set(true);
            window.close();
        }
    ));

    window.connect_close_request(glib::clone!(
        #[strong]
        state,
        move |_| {
            state.set_on_reload(None);
            if !saved.get() {
                state.set_config(original.borrow().clone());
            }
            glib::Propagation::Proceed
        }
    ));

    window
}

fn refresh_form(holder: &gtk::Box, state: &State) {
    while let Some(child) = holder.first_child() {
        holder.remove(&child);
    }
    holder.append(&form(state));
}

fn form(state: &State) -> gtk::Grid {
    let config = state.config.borrow().clone();
    let overlay = &config.overlay;

    let mut form = Form::new(state.clone());
    form.dropdown("Corner", overlay.corner, |c, v| c.overlay.corner = v);

    form.spin("Width", overlay.width, limits::WIDTH, 1.0, |c, v| {
        c.overlay.width = v;
    });

    form.spin(
        "Horizontal margin",
        overlay.margin_x,
        limits::MARGIN,
        1.0,
        |c, v| {
            c.overlay.margin_x = v;
        },
    );

    form.spin(
        "Vertical margin",
        overlay.margin_y,
        limits::MARGIN,
        1.0,
        |c, v| {
            c.overlay.margin_y = v;
        },
    );

    form.slider(
        "Background opacity",
        overlay.background_opacity,
        limits::OPACITY,
        |c, v| {
            c.overlay.background_opacity = v;
        },
    );

    form.spin(
        "Corner radius",
        overlay.border_radius,
        limits::RADIUS,
        1.0,
        |c, v| {
            c.overlay.border_radius = v;
        },
    );

    form.spin(
        "Album art size",
        overlay.art_size,
        limits::ART_SIZE,
        1.0,
        |c, v| {
            c.overlay.art_size = v;
        },
    );

    form.spin(
        "Album art radius",
        overlay.art_radius,
        limits::RADIUS,
        1.0,
        |c, v| {
            c.overlay.art_radius = v;
        },
    );

    form.switch("Click-through", overlay.click_through, |c, v| {
        c.overlay.click_through = v;
    });

    form.switch("Show time", overlay.show_time, |c, v| {
        c.overlay.show_time = v;
    });

    form.switch("Snap to edges", overlay.snap_to_edges, |c, v| {
        c.overlay.snap_to_edges = v;
    });

    form.spin(
        "Horizontal snap gap",
        overlay.snap_gap_x,
        limits::SNAP_GAP,
        1.0,
        |c, v| c.overlay.snap_gap_x = v,
    );

    form.spin(
        "Vertical snap gap",
        overlay.snap_gap_y,
        limits::SNAP_GAP,
        1.0,
        |c, v| c.overlay.snap_gap_y = v,
    );

    form.spin(
        "Poll interval (ms)",
        config.player.poll_interval_ms,
        limits::POLL_INTERVAL_MS,
        50.0,
        |c, v| c.player.poll_interval_ms = v,
    );

    form.grid
}

struct Form {
    grid: gtk::Grid,
    state: State,
    row: i32,
}

impl Form {
    fn new(state: State) -> Self {
        let grid = gtk::Grid::builder()
            .row_spacing(8)
            .column_spacing(24)
            .width_request(380)
            .build();

        Self {
            grid,
            state,
            row: 0,
        }
    }

    fn add(&mut self, label: &str, widget: &impl IsA<gtk::Widget>) {
        let label = gtk::Label::builder()
            .label(label)
            .xalign(0.0)
            .valign(gtk::Align::Center)
            .build();

        widget.set_valign(gtk::Align::Center);
        widget.set_hexpand(true);

        self.grid.attach(&label, 0, self.row, 1, 1);
        self.grid.attach(widget, 1, self.row, 1, 1);
        self.row += 1;
    }

    fn spin<T>(
        &mut self,
        label: &str,
        value: T,
        (min, max): (T, T),
        step: f64,
        set: impl Fn(&mut Config, T) + 'static,
    ) where
        T: Into<f64> + TryFrom<i32> + 'static,
    {
        let spin = gtk::SpinButton::with_range(min.into(), max.into(), step);
        spin.set_value(value.into());

        let state = self.state.clone();
        spin.connect_value_changed(move |spin| {
            if let Ok(value) = T::try_from(spin.value_as_int()) {
                update(&state, |c| set(c, value));
            }
        });

        self.add(label, &spin);
    }

    fn slider(
        &mut self,
        label: &str,
        value: f64,
        (min, max): (f64, f64),
        set: impl Fn(&mut Config, f64) + 'static,
    ) {
        let scale = gtk::Scale::with_range(gtk::Orientation::Horizontal, min, max, 0.05);
        scale.set_round_digits(2);
        scale.set_hexpand(true);
        scale.set_value(value);

        let value_label = gtk::Label::builder()
            .label(percent(value))
            .width_chars(4)
            .xalign(1.0)
            .build();

        let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        row.append(&scale);
        row.append(&value_label);

        let state = self.state.clone();
        scale.connect_value_changed(move |scale| {
            value_label.set_label(&percent(scale.value()));
            update(&state, |c| set(c, scale.value()));
        });

        self.add(label, &row);
    }

    fn switch(&mut self, label: &str, value: bool, set: impl Fn(&mut Config, bool) + 'static) {
        let switch = gtk::Switch::builder()
            .active(value)
            .halign(gtk::Align::Start)
            .valign(gtk::Align::Center)
            .build();

        let state = self.state.clone();
        switch.connect_active_notify(move |switch| {
            update(&state, |c| set(c, switch.is_active()));
        });

        self.add(label, &switch);
    }

    fn dropdown(
        &mut self,
        label: &str,
        value: Corner,
        set: impl Fn(&mut Config, Corner) + 'static,
    ) {
        let dropdown = gtk::DropDown::from_strings(&Corner::ALL.map(Corner::label));
        let index = Corner::ALL
            .iter()
            .position(|&c| c == value)
            .and_then(|i| u32::try_from(i).ok())
            .unwrap_or(0);
        dropdown.set_selected(index);

        let state = self.state.clone();
        dropdown.connect_selected_notify(move |dropdown| {
            if let Some(&corner) = Corner::ALL.get(dropdown.selected() as usize) {
                update(&state, |c| set(c, corner));
            }
        });

        self.add(label, &dropdown);
    }
}

fn update(state: &State, change: impl FnOnce(&mut Config)) {
    let mut config = state.config.borrow().clone();
    change(&mut config);
    state.set_config(config);
}

fn percent(value: f64) -> String {
    format!("{:.0}%", value * 100.0)
}

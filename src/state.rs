use std::{cell::RefCell, rc::Rc};

use crate::{config::Config, overlay::Overlay};

type ReloadHook = Box<dyn Fn(&State)>;

#[derive(Clone)]
pub struct State {
    pub config: Rc<RefCell<Config>>,
    pub overlay: Overlay,
    on_reload: Rc<RefCell<Option<ReloadHook>>>,
}

impl State {
    pub fn new(app: &gtk::Application) -> Self {
        let config = Config::load_or_default();
        let overlay = Overlay::new(app);
        overlay.apply(&config.overlay);

        Self {
            config: Rc::new(RefCell::new(config)),
            overlay,
            on_reload: Rc::default(),
        }
    }

    pub fn set_config(&self, new_config: Config) {
        let overlay_changed = {
            let current = self.config.borrow();
            if *current == new_config {
                return;
            }
            current.overlay != new_config.overlay
        };

        if overlay_changed {
            self.overlay.apply(&new_config.overlay);
        }
        self.config.replace(new_config);
    }

    // like "set_config", but for changes made to the config file on disk
    pub fn reload_config(&self, new_config: Config) {
        if *self.config.borrow() == new_config {
            return;
        }

        self.set_config(new_config);
        if let Some(hook) = &*self.on_reload.borrow() {
            hook(self);
        }
    }

    /// Applies, saves and tells an open settings window about it.
    pub fn save_config(&self, new_config: Config) -> anyhow::Result<()> {
        self.set_config(new_config);
        self.config.borrow().save()?;

        if let Some(hook) = &*self.on_reload.borrow() {
            hook(self);
        }

        Ok(())
    }

    pub fn set_on_reload(&self, hook: Option<ReloadHook>) {
        self.on_reload.replace(hook);
    }
}

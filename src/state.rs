use std::{cell::RefCell, rc::Rc};

use crate::{config::Config, overlay::Overlay};

#[derive(Clone)]
pub struct State {
    pub config: Rc<RefCell<Config>>,
    pub overlay: Overlay,
}

impl State {
    pub fn new(app: &gtk::Application) -> Self {
        let config = Config::load_or_default();
        let overlay = Overlay::new(app);
        overlay.apply(&config.overlay);

        Self {
            config: Rc::new(RefCell::new(config)),
            overlay,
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
}

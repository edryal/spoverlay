use gtk::gdk;

pub const BUILTIN_PRIORITY: u32 = gtk::STYLE_PROVIDER_PRIORITY_USER + 1;
pub const CONFIG_PRIORITY: u32 = gtk::STYLE_PROVIDER_PRIORITY_USER + 2;

pub fn load() {
    let provider = gtk::CssProvider::new();
    provider.load_from_string(include_str!("../assets/style.css"));

    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().expect("missing display"),
        &provider,
        BUILTIN_PRIORITY,
    );
}

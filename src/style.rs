use gtk::gdk;

pub fn load() {
    let provider = gtk::CssProvider::new();
    provider.load_from_string(include_str!("style.css"));

    gtk::style_context_add_provider_for_display(
        &gdk::Display::default().expect("missing display"),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_USER + 1,
    );
}

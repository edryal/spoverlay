use gtk::{gdk, gio, glib};

pub async fn load(url: &str) -> Option<gdk::Texture> {
    if url.starts_with("file://") {
        return gdk::Texture::from_file(&gio::File::for_uri(url)).ok();
    }

    let url = url.to_owned();
    match gio::spawn_blocking(move || download(&url)).await {
        Ok(Ok(bytes)) => gdk::Texture::from_bytes(&glib::Bytes::from_owned(bytes)).ok(),
        Ok(Err(e)) => {
            eprintln!("album art download failed: {e:#}");
            None
        }
        Err(_) => None,
    }
}

fn download(url: &str) -> anyhow::Result<Vec<u8>> {
    let url = url.replace(
        "https://open.spotify.com/image/",
        "https://i.scdn.co/image/",
    );

    // by default the images are 640x640px
    // ab67616d0000b273 - 640×640
    // ab67616d00001e02 - 300×300
    // ab67616d00004851 - 64×64
    let url = url.replace("ab67616d0000b273", "ab67616d00001e02");
    Ok(ureq::get(&url).call()?.body_mut().read_to_vec()?)
}

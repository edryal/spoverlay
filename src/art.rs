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
    Ok(ureq::get(&url).call()?.body_mut().read_to_vec()?)
}

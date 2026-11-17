use gtk::{gdk, gio, glib};

const SPOTIFY_ART_SIZES: [(i32, &str); 3] = [
    (64, "ab67616d00004851"),
    (300, "ab67616d00001e02"),
    (640, "ab67616d0000b273"),
];

pub fn fetch_size(pixels: i32) -> i32 {
    SPOTIFY_ART_SIZES
        .iter()
        .map(|&(size, _)| size)
        .find(|&size| size >= pixels)
        .unwrap_or(640)
}

pub async fn load(url: &str, size: i32) -> Option<gdk::Texture> {
    if url.starts_with("file://") {
        return gdk::Texture::from_file(&gio::File::for_uri(url)).ok();
    }

    let url = spotify_url(url, size);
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
    Ok(ureq::get(url).call()?.body_mut().read_to_vec()?)
}

fn spotify_url(url: &str, size: i32) -> String {
    let mut url = url.replace(
        "https://open.spotify.com/image/",
        "https://i.scdn.co/image/",
    );

    if let Some(&(_, wanted)) = SPOTIFY_ART_SIZES.iter().find(|&&(s, _)| s == size) {
        for (_, id) in SPOTIFY_ART_SIZES {
            url = url.replace(id, wanted);
        }
    }
    url
}

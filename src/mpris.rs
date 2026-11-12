use std::collections::HashMap;

use zbus::{proxy, zvariant::OwnedValue};

#[proxy(
    interface = "org.mpris.MediaPlayer2.Player",
    default_service = "org.mpris.MediaPlayer2.spotify",
    default_path = "/org/mpris/MediaPlayer2"
)]
pub trait Player {
    #[zbus(property)]
    fn metadata(&self) -> zbus::Result<HashMap<String, OwnedValue>>;

    #[zbus(property)]
    fn position(&self) -> zbus::Result<i64>;

    #[zbus(property)]
    fn playback_status(&self) -> zbus::Result<String>;
}

type Metadata = HashMap<String, OwnedValue>;

#[derive(Debug, Default, PartialEq)]
pub struct Track {
    pub title: String,
    pub artist: String,
    pub art_url: Option<String>,
    pub length: u64,
}

impl Track {
    pub fn from_metadata(mut meta: Metadata) -> Self {
        Self {
            title: take(&mut meta, "xesam:title").unwrap_or_default(),
            artist: take::<Vec<String>>(&mut meta, "xesam:artist")
                .unwrap_or_default()
                .join(", "),
            art_url: take(&mut meta, "mpris:artUrl"),
            length: take(&mut meta, "mpris:length").unwrap_or(0),
        }
    }
}

fn take<T: TryFrom<OwnedValue>>(meta: &mut Metadata, key: &str) -> Option<T> {
    T::try_from(meta.remove(key)?).ok()
}

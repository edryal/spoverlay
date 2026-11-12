use std::time::Duration;

use gtk::glib;
use zbus::proxy::CacheProperties;

use crate::{
    art,
    mpris::{PlayerProxy, Track},
    overlay::Overlay,
};

const POLL_INTERVAL: Duration = Duration::from_millis(500);

pub fn start(overlay: Overlay) {
    glib::spawn_future_local(async move {
        if let Err(e) = run(overlay).await {
            eprintln!("spotify watcher stopped: {e:#}");
        }
    });
}

async fn run(overlay: Overlay) -> anyhow::Result<()> {
    let connection = zbus::Connection::session().await?;
    let player = PlayerProxy::builder(&connection)
        .cache_properties(CacheProperties::No)
        .build()
        .await?;

    let mut current = Track::default();
    loop {
        match player.metadata().await {
            Ok(meta) => {
                let track = Track::from_metadata(meta);

                if track != current {
                    overlay.show_track(&track);

                    if track.art_url != current.art_url {
                        let texture = match &track.art_url {
                            Some(url) => art::load(url).await,
                            None => None,
                        };
                        overlay.set_art(texture.as_ref());
                    }

                    current = track;
                }

                if let Ok(position) = player.position().await
                    && current.length > 0
                {
                    overlay.set_progress(position as f64 / current.length as f64);
                }

                let status = player.playback_status().await;
                overlay.set_playing(status.is_ok_and(|s| s == "Playing"));
            }
            Err(_) => {
                overlay.set_playing(false);
                current = Track::default();
            }
        }

        glib::timeout_future(POLL_INTERVAL).await;
    }
}

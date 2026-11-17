use std::time::Duration;

use gtk::glib;
use zbus::proxy::CacheProperties;

use crate::{
    art,
    mpris::{PlayerProxy, Track},
    state::State,
};

pub fn start(state: State) {
    glib::spawn_future_local(async move {
        if let Err(e) = run(state).await {
            eprintln!("spotify watcher stopped: {e:#}");
        }
    });
}

// TODO: react to mpris PropertiesChanged signals instead of polling every tick
async fn run(state: State) -> anyhow::Result<()> {
    let connection = zbus::Connection::session().await?;
    let player = PlayerProxy::builder(&connection)
        .cache_properties(CacheProperties::No)
        .build()
        .await?;

    let mut current = Track::default();
    let mut art_size = 0;
    loop {
        if let Ok(meta) = player.metadata().await {
            let track = Track::from_metadata(meta);
            let playing = player.playback_status().await.is_ok_and(|s| s == "Playing");

            let wanted_art_size = art::fetch_size(state.overlay.art_pixels());
            let art_changed = track.art_url != current.art_url || wanted_art_size != art_size;

            if track != current {
                state.overlay.show_track(&track);
            }

            if art_changed {
                let texture = match &track.art_url {
                    Some(url) => art::load(url, wanted_art_size).await,
                    None => None,
                };
                state.overlay.set_art(texture.as_ref());
                art_size = wanted_art_size;
            }
            current = track;

            state.overlay.set_playing(playing);

            // microseconds to milliseconds in a u32, which converts to f64 exactly
            if playing
                && let Ok(length_ms) = u32::try_from(current.length / 1000)
                && length_ms > 0
                && let Ok(position) = player.position().await
                && let Ok(position_ms) = u32::try_from(position / 1000)
            {
                let fraction = f64::from(position_ms) / f64::from(length_ms);
                state.overlay.set_progress(fraction);
            }
        } else {
            state.overlay.set_playing(false);
            current = Track::default();
        }

        let interval = state.config.borrow().player.poll_interval_ms;
        glib::timeout_future(Duration::from_millis(u64::from(interval))).await;
    }
}

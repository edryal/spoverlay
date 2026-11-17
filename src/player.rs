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

const IDLE_INTERVAL: Duration = Duration::from_secs(2);

async fn run(state: State) -> anyhow::Result<()> {
    let connection = zbus::Connection::session().await?;
    let player = PlayerProxy::builder(&connection)
        .cache_properties(CacheProperties::No)
        .build()
        .await?;

    let mut current = Track::default();
    let mut art_size = 0;
    loop {
        let interval = state.config.borrow().player.poll_interval_ms;
        let interval = Duration::from_millis(u64::from(interval));

        // overlay is hidden, so just skip
        if !state.overlay.is_enabled() {
            glib::timeout_future(interval).await;
            continue;
        }

        let Ok(meta) = player.metadata().await else {
            state.overlay.set_playing(false);
            current = Track::default();
            glib::timeout_future(interval.max(IDLE_INTERVAL)).await;
            continue;
        };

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

        // Microseconds to milliseconds in a u32, which converts to f64 exactly
        if playing
            && let Ok(length_ms) = u32::try_from(current.length / 1000)
            && length_ms > 0
            && let Ok(position) = player.position().await
            && let Ok(position_ms) = u32::try_from(position / 1000)
        {
            state.overlay.set_progress(position_ms, length_ms);
        }

        glib::timeout_future(interval).await;
    }
}

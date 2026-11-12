# spoverlay

Spotify now-playing overlay (GTK 4 + layer-shell).

## Dependencies

- `gtk4`: bindings for gtk4
- `gtk4-layer-shell`: turns the gtk window into a wayland layer-shell surface
- `zbus`: read spotify data using mpris over D-Bus
- `ureq`: small http client for downloading album art
- `anyhow`: easy error handling
- `ksni`: systray (async-io)
- `async-channel`: sending tray clicks to the GTK thread

Planned:

- `serde`: converting data to and from toml
- `toml`: save and load config files
- `directories`: standard locations that respect XDG

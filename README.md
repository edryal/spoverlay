# spoverlay

Small spotify "now playing" overlay for wayland

![Overlay](screenshots/overlay.png)

## Features

- Album art, title, artist, progress bar and elapsed / total time
- Hides automatically when playback is paused or spotify is closed
- Click-through, so it never gets in the way of the window under it
- Tray icon to show or hide the overlay and open the settings
- Settings window with live preview
- Config file that reloads automatically

![Settings](screenshots/settings.png)

## Requirements

- A Wayland compositor with layer-shell support
- GTK 4.14 or newer and `gtk4-layer-shell`
- The spotify desktop client (it's read over MPRIS / D-Bus)

On Arch:

```sh
sudo pacman -S gtk4 gtk4-layer-shell
```

## Installation

```sh
git clone https://codeberg.org/edryal/spoverlay.git
cd spoverlay
make install
```

## Usage

Start `spoverlay` with your session or just whenever, and optionally bind a key to show or hide
the overlay. It has auto-hide based on playback but sometimes you want to manually toggle it.
For example on Hyprland:

```lua
hl.bind("F3", hl.dsp.exec_cmd("spoverlay --toggle"))
```

## Configuration

Everything can be changed from **Customize...** in the tray menu. The settings
are stored in `~/.config/spoverlay/config.toml`, which you can also edit by hand

```toml
[overlay]
corner = "top-right"        # top-left, top-right, bottom-left, bottom-right
width = 300                 # 150 to 800
margin_x = 12               # 0 to 200
margin_y = 5                # same as margin_x
background_opacity = 0.8    # 0.0 to 1.0
border_radius = 12          # 0 to 40
art_size = 64               # 16 to 256
art_radius = 6              # same as border_radius
click_through = true
show_time = true

[player]
poll_interval_ms = 500      # 100 to 5000
```

These are the defaults. Missing keys use the default, and out-of-range values
are clamped to the nearest allowed value.

## Built with

- `gtk4`: bindings for GTK 4
- `gtk4-layer-shell`: turns the GTK window into a Wayland layer-shell surface
- `zbus`: reads Spotify data using MPRIS over D-Bus
- `ureq`: small HTTP client for downloading album art
- `anyhow`: easy error handling
- `ksni`: system tray (async-io)
- `async-channel`: sending tray clicks to the GTK thread
- `serde`: converting data to and from TOML
- `toml`: saving and loading the config file
- `directories`: standard locations that respect XDG

## License

[GPL-3.0](LICENSE)

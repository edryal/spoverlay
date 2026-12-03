use std::{fs, io, path::PathBuf};

use anyhow::Context;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

pub mod limits {
    pub const WIDTH: (i32, i32) = (150, 800);
    // big enough to place the overlay anywhere on very large screens
    pub const MARGIN: (i32, i32) = (0, 10_000);
    pub const SNAP_GAP: (i32, i32) = (0, 200);
    pub const OPACITY: (f64, f64) = (0.0, 1.0);
    pub const RADIUS: (u32, u32) = (0, 40);
    pub const ART_SIZE: (i32, i32) = (16, 256);
    pub const POLL_INTERVAL_MS: (u32, u32) = (100, 5000);
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Corner {
    TopLeft,
    #[default]
    TopRight,
    BottomLeft,
    BottomRight,
}

impl Corner {
    pub const ALL: [Self; 4] = [
        Self::TopLeft,
        Self::TopRight,
        Self::BottomLeft,
        Self::BottomRight,
    ];

    pub fn from_sides(left: bool, top: bool) -> Self {
        match (left, top) {
            (true, true) => Self::TopLeft,
            (false, true) => Self::TopRight,
            (true, false) => Self::BottomLeft,
            (false, false) => Self::BottomRight,
        }
    }

    pub fn is_left(self) -> bool {
        matches!(self, Self::TopLeft | Self::BottomLeft)
    }

    pub fn is_top(self) -> bool {
        matches!(self, Self::TopLeft | Self::TopRight)
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::TopLeft => "Top left",
            Self::TopRight => "Top right",
            Self::BottomLeft => "Bottom left",
            Self::BottomRight => "Bottom right",
        }
    }
}

#[derive(Serialize, Deserialize, Default, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct Config {
    pub overlay: OverlayConfig,
    pub player: PlayerConfig,
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq)]
#[serde(default)]
pub struct OverlayConfig {
    pub width: i32,
    pub margin_x: i32,
    pub margin_y: i32,
    pub corner: Corner,
    pub background_opacity: f64,
    pub border_radius: u32,
    pub art_size: i32,
    pub art_radius: u32,
    pub click_through: bool,
    pub show_time: bool,
    pub snap_to_edges: bool,
    pub snap_gap_x: i32,
    pub snap_gap_y: i32,
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self {
            width: 300,
            margin_x: 12,
            margin_y: 5,
            corner: Corner::default(),
            background_opacity: 0.8,
            border_radius: 12,
            art_size: 64,
            art_radius: 6,
            click_through: true,
            show_time: true,
            snap_to_edges: true,
            snap_gap_x: 12,
            snap_gap_y: 5,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(default)]
pub struct PlayerConfig {
    pub poll_interval_ms: u32,
}

impl Default for PlayerConfig {
    fn default() -> Self {
        Self {
            poll_interval_ms: 500,
        }
    }
}

impl Config {
    pub fn load() -> anyhow::Result<Self> {
        let path = toml_file()?;
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e.into()),
        };

        let mut config: Self = toml::from_str(&text)?;
        config.sanitize();

        Ok(config)
    }

    pub fn load_or_default() -> Self {
        Self::load().unwrap_or_else(|e| {
            eprintln!("config: {e:#}, using defaults");
            Self::default()
        })
    }

    pub fn save(&self) -> anyhow::Result<()> {
        fs::create_dir_all(dir()?)?;
        let file = toml_file()?;
        let temp_file = file.with_extension("toml.temp");

        let text = toml::to_string_pretty(self)?;
        fs::write(&temp_file, text)?;
        fs::rename(temp_file, file)?;
        Ok(())
    }

    // clamp values just in case someone shoots themselves in the foot
    // trying random numbers or in case of typos after playing with the config file
    fn sanitize(&mut self) {
        let overlay = &mut self.overlay;

        clamp(&mut overlay.width, limits::WIDTH);
        clamp(&mut overlay.margin_x, limits::MARGIN);
        clamp(&mut overlay.margin_y, limits::MARGIN);
        clamp(&mut overlay.background_opacity, limits::OPACITY);
        clamp(&mut overlay.border_radius, limits::RADIUS);
        clamp(&mut overlay.art_size, limits::ART_SIZE);
        clamp(&mut overlay.art_radius, limits::RADIUS);
        clamp(&mut overlay.snap_gap_x, limits::SNAP_GAP);
        clamp(&mut overlay.snap_gap_y, limits::SNAP_GAP);
        clamp(&mut self.player.poll_interval_ms, limits::POLL_INTERVAL_MS);
    }
}

fn clamp<T: PartialOrd + Copy>(value: &mut T, (min, max): (T, T)) {
    if *value < min {
        *value = min;
    } else if *value > max {
        *value = max;
    }
}

pub fn dir() -> anyhow::Result<PathBuf> {
    let dirs = ProjectDirs::from("org", "codeberg.edryal", "spoverlay")
        .context("could not determine home directory")?;
    Ok(dirs.config_dir().to_path_buf())
}

pub fn toml_file() -> anyhow::Result<PathBuf> {
    Ok(dir()?.join("config.toml"))
}

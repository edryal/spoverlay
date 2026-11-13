use std::{fs, io, path::PathBuf};

use anyhow::Context;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum Corner {
    TopLeft,
    #[default]
    TopRight,
    BottomLeft,
    BottomRight,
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
}

impl Default for OverlayConfig {
    fn default() -> Self {
        Self {
            width: 300,
            margin_x: 12,
            margin_y: 5,
            corner: Corner::default(),
            background_opacity: 0.7,
            border_radius: 14,
            art_size: 64,
            art_radius: 8,
            click_through: true,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(default)]
pub struct PlayerConfig {
    pub poll_interval_ms: u64,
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
        self.overlay.width = self.overlay.width.clamp(150, 800);
        self.overlay.margin_x = self.overlay.margin_x.clamp(0, 200);
        self.overlay.margin_y = self.overlay.margin_y.clamp(0, 200);
        self.overlay.background_opacity = self.overlay.background_opacity.clamp(0.0, 1.0);

        self.overlay.border_radius = self.overlay.border_radius.clamp(0, 40);
        self.overlay.art_size = self.overlay.art_size.clamp(16, 256);
        self.overlay.art_radius = self.overlay.art_radius.clamp(0, 40);

        self.player.poll_interval_ms = self.player.poll_interval_ms.clamp(100, 5000);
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

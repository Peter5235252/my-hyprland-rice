use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    pub wallpaper_dirs: Vec<PathBuf>,
    pub hypr_wallpaper_path: PathBuf,
    pub default_scheme: String,
    pub default_mode: String,
    pub default_contrast: f64,
    pub monitors: Vec<String>,
    pub waybar_colors_path: PathBuf,
    pub walker_colors_path: PathBuf,
    pub wlogout_css_path: PathBuf,
    pub thumbnail_size: u32,
}

impl Default for Config {
    fn default() -> Self {
        let home = dirs::home_dir().unwrap_or_default();
        Self {
            wallpaper_dirs: vec![home.join("Pictures").join("Wallpapers")],
            hypr_wallpaper_path: home.join(".config").join("hypr").join("wallpaper.png"),
            default_scheme: "scheme-tonal-spot".into(),
            default_mode: "dark".into(),
            default_contrast: 0.0,
            monitors: vec!["DP-3".into()],
            waybar_colors_path: home.join(".config").join("waybar").join("colors.css"),
            walker_colors_path: home.join(".config").join("walker").join("colors.css"),
            wlogout_css_path: home.join(".config").join("wlogout").join("style.css"),
            thumbnail_size: 200,
        }
    }
}

impl Config {
    pub fn load() -> color_eyre::Result<Self> {
        let config_dir = dirs::config_dir()
            .unwrap_or_default()
            .join("wallpicker");
        std::fs::create_dir_all(&config_dir)?;
        let config_path = config_dir.join("wallpicker.toml");

        if config_path.exists() {
            let content = std::fs::read_to_string(&config_path)?;
            Ok(toml::from_str(&content)?)
        } else {
            let cfg = Config::default();
            let content = toml::to_string_pretty(&cfg)?;
            std::fs::write(&config_path, &content)?;
            Ok(cfg)
        }
    }
}

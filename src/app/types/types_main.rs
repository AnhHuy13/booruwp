use crate::app::types::types_set_wallpaper::WallpaperMode;

#[derive(Debug, Clone, Default)]
pub struct App {
    pub include_tag: Vec<String>,
    pub exclude_tag: Vec<String>,
    pub rating: String,
    pub ratio: String,
}

#[derive(Debug, Clone, Default)]
pub struct Config {
    pub is_wallpaper: bool,
    pub output_file: String,
    pub wallpaper_mode: WallpaperMode,
}

use clap::ValueEnum;

#[derive(Copy, Clone, Debug, PartialEq, Eq, ValueEnum, Default)]
pub enum WallpaperMode {
    #[default]
    Crop,
    Fit,
    Stretch,
    Center,
    Tile,
    Span,
}

impl From<WallpaperMode> for wallpaper::Mode {
    fn from(mode: WallpaperMode) -> Self {
        match mode {
            WallpaperMode::Crop => wallpaper::Mode::Crop,
            WallpaperMode::Fit => wallpaper::Mode::Fit,
            WallpaperMode::Stretch => wallpaper::Mode::Stretch,
            WallpaperMode::Center => wallpaper::Mode::Center,
            WallpaperMode::Tile => wallpaper::Mode::Tile,
            WallpaperMode::Span => wallpaper::Mode::Span,
        }
    }
}

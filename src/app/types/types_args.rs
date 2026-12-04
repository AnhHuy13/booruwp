use crate::app::types::types_rating::Rating;
use crate::app::types::types_ratio::parse_ratio;
use crate::app::types::types_set_wallpaper::WallpaperMode;
use clap::{ArgAction, Parser};

#[derive(Parser, Debug)]
#[command(
    version,
    about = "Install an image from Danbooru and set it to your wallpaper"
)]

pub struct Args {
    /// The tag you want to be included in your image
    #[arg(short = 'i', long = "include", num_args = 1.., required = true)]
    pub include_tag: Vec<String>,
    /// The tag you DON'T WANT to be included in your image
    #[arg(short = 'e', long = "exclude", num_args = 1.., required = false)]
    pub exclude_tag: Vec<String>,
    /// Content rating (NSFW) level of the image
    #[arg(short = 'n', long = "rating", value_enum, num_args = 1.., value_delimiter = ',', required = false)]
    pub rating: Vec<Rating>,
    /// Ratio of the image
    /// Support "auto", "any" or type any ratio like "16/9", "16:9", "16x9", "16/10" ,...
    /// Support "/", ":", "x" for seperating width and height
    #[arg(short = 'r', long = "ratio", value_parser = parse_ratio, num_args = 1, default_value_t = String::from("auto"))]
    pub ratio: String,
    /// Set how the wallpaper should be set
    #[arg(long = "wallpaper-mode", value_enum, num_args = 1, default_value_t)]
    pub wallpaper_mode: WallpaperMode,
    /// Output of the file.
    ///
    /// If the output is pass as an dictionary, then the tool will generate a
    /// name file "{id}_{year}-{month}-{day}_{hour}-{minute}-{second}".
    /// The date is based on UTC time.
    ///
    /// If this isn't pass, then the image will be deleted after finish.
    #[arg(short = 'o', long = "output", default_value_t = String::new())]
    pub output_file: String,
    /// No need for wallpaper
    #[arg(long = "no-wallpaper", action = ArgAction::SetFalse)]
    pub is_wallpaper: bool,
}

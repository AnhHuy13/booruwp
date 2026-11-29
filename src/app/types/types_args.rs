use crate::app::types::types_rating::Rating;
use crate::app::types::types_ratio::parse_ratio;
use clap::Parser;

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
    #[arg(short = 'e', long = "exclude", num_args = 1..)]
    pub exclude_tag: Vec<String>,
    /// Content rating (NSFW) level of the image
    #[arg(short = 'n', long = "rating", value_enum, num_args = 1.., value_delimiter = ',')]
    pub rating: Vec<Rating>,
    /// Ratio of the image
    #[arg(short = 'r', long = "ratio", value_parser = parse_ratio, num_args = 1)]
    pub ratio: String,
    /// Skip checking tags (use this if the you know the tags are valid, otherwise it won't work)
    #[arg(long = "no-check-tag", action = clap::ArgAction::SetFalse, default_value_t = true)]
    pub is_check_tag: bool,
}

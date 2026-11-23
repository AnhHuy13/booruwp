use clap::{Parser, ValueEnum};

#[derive(ValueEnum, Clone, Debug, PartialEq, Default, Copy)]
pub enum Rating {
    #[value(alias = "g", alias = "general")]
    #[default]
    General,
    #[value(alias = "s", alias = "sensitive")]
    Sensitive,
    #[value(alias = "q", alias = "questionable")]
    Questionable,
    #[value(alias = "e", alias = "explicit")]
    Explicit,
}

impl Rating {
    // converting to params
    pub fn as_booru_tag(&self) -> &'static str {
        match self {
            Rating::General => "rating:general",
            Rating::Sensitive => "rating:sensitive",
            Rating::Questionable => "rating:questionable",
            Rating::Explicit => "rating:explicit",
        }
    }
}

#[derive(Parser, Debug)]
#[command(version, about = "Install an image from Danbooru and set it to your wallpaper")]
pub struct Args {
    /// The tag you want to be included in your image
    #[arg(short = 'i', long = "include", num_args = 1.., required = true)]
    pub include_tag: Vec<String>,
    /// The tag you DON'T WANT to be included in your image
    #[arg(short = 'e', long = "exclude", num_args = 1..)]
    pub exclude_tag: Vec<String>,
    /// Content rating (NSFW) level of the image
    #[arg(short = 'n', long = "nsfw-level", value_enum, default_value_t = Rating::General)]
    pub rating: Rating,
}

#[derive(Debug, Clone, Default)]
pub struct App {
    pub include_tag: Vec<String>,
    pub exclude_tag: Vec<String>,
    pub rating: Rating,
}

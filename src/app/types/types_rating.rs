use clap::ValueEnum;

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
    pub fn convert_short_str(&self) -> &'static str {
        match self {
            Rating::General => "g",
            Rating::Sensitive => "s",
            Rating::Questionable => "q",
            Rating::Explicit => "e",
        }
    }
    pub fn as_booru_tags(rating: &[Rating]) -> Option<String> {
        let mut rating: Vec<&str> = rating.iter().map(|a| a.convert_short_str()).collect();
        rating.sort();
        rating.dedup();

        if rating.is_empty() || rating.len() == 4 {
            return None;
        }

        Some(format!("rating:{}", rating.join(",")))
    }
}

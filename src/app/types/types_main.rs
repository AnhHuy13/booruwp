#[derive(Debug, Clone, Default)]
pub struct App {
    pub include_tag: Vec<String>,
    pub exclude_tag: Vec<String>,
    pub rating: String,
}

#[derive(Debug, Clone, Default)]
pub struct Config {
    pub is_check_tag: bool,
}

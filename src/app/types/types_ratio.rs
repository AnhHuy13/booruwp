pub fn parse_ratio(s: &str) -> Result<String, Box<dyn std::error::Error>> {
    let s = s.to_string();
    let parts: Result<Vec<u32>, Box<dyn std::error::Error> = s
        .split(['/', ':', 'x'])
        .map(|a| a.parse::<u32>())
        .collect()?;

    Ok(s)
}

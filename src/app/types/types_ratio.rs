use crate::app::instructions::sys::wallpaper::take_desktop_size;

/// Takes ratio (which is width/height)
fn _fuzzy(ratio: f32) -> String {
    let fuz = 0.25;
    return format!("{:.2}..{:.2}", ratio - fuz, ratio + fuz);
}

pub fn parse_ratio(s: &str) -> Result<String, Box<dyn std::error::Error + Send + Sync + 'static>> {
    let _ = match s {
        "auto" => {
            let a = take_desktop_size()?;
            let res = format!("ratio:{}", _fuzzy(a.0 / a.1));
            return Ok(res);
        }
        "any" => return Ok("".to_string()),
        _ => {}
    };

    let parts: Vec<f32> = s
        .to_string()
        .split(['/', ':', 'x'])
        .map(|a| {
            let _ = a.replace(',', ".").parse::<f32>();
            a.parse::<f32>()
        })
        .collect::<Result<Vec<f32>, _>>()?;

    if parts.len() == 1 {
        let res = format!("ratio:{}", _fuzzy(parts[0]));
        return Ok(res);
    } else if parts.len() == 2 {
        let res = format!("ratio:{}", _fuzzy(parts[0] / parts[1]));
        return Ok(res);
    } else {
        return Err("Ratio is not valid!".into());
    }
}

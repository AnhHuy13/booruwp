use chrono::{Datelike, Timelike, Utc};
use reqwest::Client;
use reqwest::header::USER_AGENT;
use std::io::Cursor;
use std::path::Path;

fn convert_to_png(buffer: &[u8]) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let img = image::load_from_memory(buffer)?;
    let mut encoded_image = Cursor::new(Vec::new());

    img.write_to(&mut encoded_image, image::ImageFormat::Jpeg)?;
    let result: Vec<u8> = encoded_image.into_inner();
    Ok(result)
}

pub fn generate_file_name(id: u32, dir: &str) -> Result<String, Box<dyn std::error::Error>> {
    let path = Path::new(dir);

    let now = Utc::now();
    let file_name = format!(
        "{}_{}-{}-{}_{}-{}-{}.png",
        id,
        now.year(),
        now.month(),
        now.day(),
        now.hour(),
        now.minute(),
        now.second()
    );

    let res = path.join(file_name);
    let res = res.display().to_string();

    Ok(res)
}

pub async fn fetch_image(
    link_image: String,
    path_file: &str,
    client: Client,
) -> Result<(), Box<dyn std::error::Error>> {
    let response = client
        .get(link_image)
        .header(USER_AGENT, "personal cli tool")
        .send()
        .await?
        .error_for_status()?
        .bytes()
        .await?
        .to_vec();

    let response = response.as_ref() as &[u8];
    let img = convert_to_png(response)?;
    let path_file: String = path_file.to_string();

    let _ = std::fs::write(path_file, img)?;

    Ok(())
}

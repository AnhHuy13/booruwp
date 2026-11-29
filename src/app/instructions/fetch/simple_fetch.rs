use crate::app::types::types_main::App;
use reqwest::Client;
use reqwest::header::USER_AGENT;
use serde::{Deserialize, Deserializer, Serialize};
use tracing::debug;

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Response {
    pub id: u32,
    #[serde(deserialize_with = "string_to_list_string")]
    pub tag_string: Vec<String>,
    #[serde(default)]
    pub file_url: Option<String>,
}

/// Found : Response, last_id, before_id
///
/// Not Found: last_id, before_id
#[derive(Debug, Clone)]
pub enum FetchResult {
    Found(Vec<Response>, u32, u32),
    NotFound(u32, u32),
}

fn string_to_list_string<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    Ok(s.split_whitespace().map(|a| a.to_string()).collect())
}

pub async fn fetch_tags_simple(
    tag_fetch: &[String],
    data: &App,
    before_id: u32,
    client: &Client,
) -> Result<FetchResult, Box<dyn std::error::Error + Send + Sync>> {
    let request_url = format!(
        "https://danbooru.donmai.us/posts.json?tags={} {}&limit=200&page=b{}&only=id,tag_string,file_url",
        tag_fetch.join("%20"),
        data.rating,
        before_id
    );

    debug!("{}", request_url);
    let response: Vec<Response> = client
        .get(request_url)
        .header(USER_AGENT, "curl/7.81.0")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    // nếu mà response trả về rỗng thì nguyên range từ 1..before_id không hợp lệ
    if response.is_empty() {
        return Ok(FetchResult::NotFound(1, before_id));
    }

    let last_id = response[response.len() - 1].id;

    let response: Vec<Response> = response
        .into_iter()
        .filter(|c| match &c.file_url {
            Some(a) => !a.is_empty(),
            None => false,
        })
        .filter(|c| data.include_tag.iter().all(|a| c.tag_string.contains(a)))
        .filter(|c| !data.exclude_tag.iter().any(|a| c.tag_string.contains(a)))
        .collect();

    if response.is_empty() {
        return Ok(FetchResult::NotFound(last_id, before_id));
    } else {
        return Ok(FetchResult::Found(response, last_id, before_id));
    }
}

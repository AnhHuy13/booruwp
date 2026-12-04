use crate::app::{
    instructions::fetch::simple_fetch::FetchResult::NotFound, types::types_main::App,
};
use reqwest::Client;
use reqwest::header::USER_AGENT;
use serde::{Deserialize, Deserializer, Serialize};
use tokio::time::{Duration, sleep};
use tracing::debug;

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
pub struct Response {
    pub id: u32,
    #[serde(deserialize_with = "string_to_list_string")]
    pub tag_string: Vec<String>,
    #[serde(default)]
    pub file_url: Option<String>,
}

/// [before_id======id_chose======after_id]
#[derive(Debug, Clone, Default)]
pub struct NotFoundResult {
    pub last_id: Option<u32>,
    pub id_chose: u32,
    pub after_id: Option<u32>,
}

/// Found : Response
///
/// Not Found: NotFound
#[derive(Debug, Clone)]
pub enum FetchResult {
    Found(Vec<Response>),
    NotFound(NotFoundResult),
}

fn string_to_list_string<'de, D>(deserializer: D) -> Result<Vec<String>, D::Error>
where
    D: Deserializer<'de>,
{
    let s = String::deserialize(deserializer)?;
    Ok(s.split_whitespace().map(|a| a.to_string()).collect())
}

async fn _fetch_url(
    link: String,
    client: &Client,
) -> Result<Vec<Response>, Box<dyn std::error::Error + Send + Sync>> {
    let response: Vec<Response> = client
        .get(link)
        .header(USER_AGENT, "personal cli tool")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    return Ok(response);
}

pub async fn fetch_tags_check(
    tag_fetch: &[String],
    data: &App,
    id_chosen: u32,
    all_total_posts: u32,
    client: &Client,
) -> Result<FetchResult, Box<dyn std::error::Error + Send + Sync>> {
    let request_url_before = format!(
        "https://danbooru.donmai.us/posts.json?tags={} {} {}&limit=200&page=b{}&only=id,tag_string,file_url",
        tag_fetch.join("%20"),
        data.rating,
        data.ratio,
        id_chosen + 1 //if the id is the post we need then it will miss it so +1 will do that
    );
    let request_url_after = format!(
        "https://danbooru.donmai.us/posts.json?tags={} {} {}&limit=200&page=a{}&only=id,tag_string,file_url",
        tag_fetch.join("%20"),
        data.rating,
        data.ratio,
        id_chosen
    );

    let (before, after) = tokio::join!(
        async {
            debug!("Calling BEFORE url for {}", id_chosen);
            _fetch_url(request_url_before, client).await
        },
        async {
            sleep(Duration::from_secs_f64(rand::random_range(0.3..1.0))).await;
            debug!("Calling AFTER url for {}", id_chosen);
            _fetch_url(request_url_after, client).await
        }
    );

    let before = before?;
    let after = after?;

    if before.is_empty() & after.is_empty() {
        return Ok(NotFound(NotFoundResult {
            last_id: Some(1),
            id_chose: id_chosen,
            after_id: Some(all_total_posts),
        }));
    }

    let last_before_id = before.last().map(|a| a.id);
    let first_after_id = after.last().map(|a| a.id);

    let result: Vec<Response> = before
        .into_iter()
        .chain(after)
        .filter(|c| match &c.file_url {
            Some(a) => !a.is_empty(),
            None => false,
        })
        .filter(|c| data.include_tag.iter().all(|a| c.tag_string.contains(a)))
        .filter(|c| !data.exclude_tag.iter().any(|a| c.tag_string.contains(a)))
        .collect();

    if result.is_empty() {
        return Ok(NotFound(NotFoundResult {
            last_id: last_before_id,
            id_chose: id_chosen,
            after_id: first_after_id,
        }));
    } else {
        return Ok(FetchResult::Found(result));
    }
}

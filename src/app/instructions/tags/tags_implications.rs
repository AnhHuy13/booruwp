use std::collections::HashSet;

use reqwest::Client;
use reqwest::header::USER_AGENT;
use serde::{Deserialize, Serialize};
use tracing::debug;

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
struct Response {
    consequent_name: String,
}

fn _remove_item_in_consequent(
    include_tag: Vec<String>,
    consequent_list: HashSet<String>,
) -> (Vec<String>, i32) {
    let include_tag_list: HashSet<String> = include_tag.iter().cloned().collect();

    //count how much item removed
    let mut unnecessary_list: Vec<String> = vec![];

    let mut result_include: HashSet<String> = HashSet::default();
    for item in include_tag_list.iter() {
        if !consequent_list.contains(item) {
            result_include.insert(item.to_string());
        } else {
            unnecessary_list.push(item.to_string());
        }
    }

    let count = unnecessary_list.len() as i32;

    debug!(
        "Removed {} unnecessary items ({})",
        count,
        unnecessary_list
            .into_iter()
            .map(|a| format!("\"{}\"", a))
            .collect::<Vec<String>>()
            .join(", "),
    );

    (result_include.into_iter().collect(), count)
}

/// Return: List of tag will be included (excluded is not needed since it is local-filtering and
///
/// doesn't affect too much to the result)
pub async fn tags_implications(
    include_tag: Vec<String>,
    client: &Client,
) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let request_url = format!(
        "https://danbooru.donmai.us/tag_implications.json?search[antecedent_name_comma]={}&search[status]=active&only=antecedent_name,consequent_name",
        include_tag.join(","),
    );

    let response: Vec<Response> = client
        .get(request_url)
        .header(USER_AGENT, "personal cli tool")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let consequent_list: HashSet<String> =
        response.into_iter().fold(HashSet::default(), |mut acc, c| {
            acc.insert(c.consequent_name);
            acc
        });

    let result = _remove_item_in_consequent(include_tag, consequent_list);
    Ok(result.0)
}

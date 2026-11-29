use std::collections::HashSet;

use crate::app::types::types_main::App;
use reqwest::Client;
use reqwest::header::USER_AGENT;
use serde::{Deserialize, Serialize};
use tracing::info;

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
struct Response {
    consequent_name: String,
}

fn _remove_item_in_consequent(data: &App, consequent_list: HashSet<String>) -> (App, i32) {
    let include_tag_list: HashSet<String> = data.include_tag.iter().cloned().collect();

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

    info!(
        "Removed {} unnecessary item{} ({})",
        count,
        if count == 1 { "" } else { "s" },
        unnecessary_list
            .into_iter()
            .map(|a| format!("\"{}\"", a))
            .collect::<Vec<String>>()
            .join(", "),
    );

    (
        App {
            include_tag: result_include.into_iter().collect(),
            exclude_tag: data.exclude_tag.clone(),
            rating: data.rating.clone(),
        },
        count,
    )
}

pub async fn tags_implications(
    data: &App,
    client: &Client,
) -> Result<App, Box<dyn std::error::Error>> {
    let mut temp = String::default();
    if !data.exclude_tag.is_empty() {
        temp = format!(",{}", data.exclude_tag.join(","))
    }

    let request_url = format!(
        "https://danbooru.donmai.us/tag_implications.json?search[antecedent_name_comma]={}{}&search[status]=active&only=antecedent_name,consequent_name",
        data.include_tag.join(","),
        temp
    );

    let response: Vec<Response> = client
        .get(request_url)
        .header(USER_AGENT, "curl/7.81.0")
        .send()
        .await?
        .json()
        .await?;

    let consequent_list: HashSet<String> =
        response.into_iter().fold(HashSet::default(), |mut acc, c| {
            acc.insert(c.consequent_name);
            acc
        });

    let result = _remove_item_in_consequent(data, consequent_list);
    Ok(result.0)
}

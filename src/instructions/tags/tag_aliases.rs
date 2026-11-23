use std::collections::HashMap;
use std::collections::HashSet;

use crate::types::App;
use reqwest::Client;
use reqwest::header::USER_AGENT;
use serde::{Deserialize, Serialize};
use tracing::{error, info};

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
struct Aliases {
    antecedent_name: String,
    consequent_name: String,
}

fn _check_duplicate(data: &App) -> Option<HashSet<String>> {
    let include_tag_list: HashSet<String> = data
        .include_tag
        .clone()
        .into_iter()
        .map(|a| a)
        .collect();
    let exclude_tag_list: HashSet<String> = data
        .exclude_tag
        .clone()
        .into_iter()
        .map(|a| a)
        .collect();

    if exclude_tag_list.is_empty() {
        return None;
    }

    let mut acc: HashSet<String> = HashSet::default();
    for item in include_tag_list.iter() {
        if exclude_tag_list.contains(item) {
            acc.insert(item.to_string());
        }
    }

    if acc.is_empty() {
        return None;
    }

    Some(acc)
}

pub async fn tag_aliases(data: &mut App, client: &Client) -> Result<App, Box<dyn std::error::Error>> {
    let mut temp = String::default();
    if !data.exclude_tag.is_empty() {
        temp = format!(",{}", data.exclude_tag.join(","))
    }

    let request_url = format!(
        "https://danbooru.donmai.us/tag_aliases.json?search[antecedent_name_comma]={}{}&search[status]=active&only=antecedent_name,consequent_name",
        data.include_tag.join(","),
        temp
    );

    let response: Vec<Aliases> = client
        .get(request_url)
        .header(USER_AGENT, "curl/7.81.0")
        .send()
        .await?
        .json()
        .await?;

    let tags: HashMap<String, String> = response
        .into_iter()
        .map(|a| (a.antecedent_name, a.consequent_name))
        .collect();

    for item in data
        .include_tag
        .iter_mut()
        .chain(data.exclude_tag.iter_mut())
    {
        if let Some(a) = tags.get(item) {
            info!("Replacing {} to {}", item, a);
            *item = a.clone();
        }
    }

    if let Some(a) = _check_duplicate(data) {
        let error_msg = format!(
            "{} is found in both Include and Exclude!",
            a.into_iter()
                .collect::<Vec<String>>()
                .join(",")
        );

        error!("{}", error_msg);
        return Err(error_msg.into());
    }

    info!("Tag aliases normalized and validated successfully");
    Ok(data.clone())
}

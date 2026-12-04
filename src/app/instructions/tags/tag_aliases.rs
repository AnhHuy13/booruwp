use reqwest::Client;
use reqwest::header::USER_AGENT;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::collections::HashSet;
use tracing::{error, info};

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
struct Aliases {
    antecedent_name: String,
    consequent_name: String,
}

fn _check_duplicate(
    exclude_tag: &Vec<String>,
    include_tag: &Vec<String>,
) -> Option<HashSet<String>> {
    let include_tag_list: HashSet<&str> = include_tag.iter().map(|a| a.as_str()).collect();
    let exclude_tag_list: HashSet<&str> = exclude_tag.iter().map(|a| a.as_str()).collect();

    if exclude_tag_list.is_empty() {
        return None;
    }

    let mut acc: HashSet<String> = HashSet::default();
    for item in include_tag_list.iter() {
        if exclude_tag_list.contains(*item) {
            acc.insert(item.to_string());
        }
    }

    if acc.is_empty() {
        return None;
    }

    Some(acc)
}

/// Return include_tag and exclude_tag
pub async fn tag_aliases(
    mut include_tag: Vec<String>,
    mut exclude_tag: Vec<String>,
    client: &Client,
) -> Result<(Vec<String>, Vec<String>), Box<dyn std::error::Error>> {
    let mut temp = String::default();
    if !exclude_tag.is_empty() {
        temp = format!(",{}", exclude_tag.join(","))
    }

    let request_url = format!(
        "https://danbooru.donmai.us/tag_aliases.json?search[antecedent_name_comma]={}{}&search[status]=active&only=antecedent_name,consequent_name",
        include_tag.join(","),
        temp
    );

    let response: Vec<Aliases> = client
        .get(request_url)
        .header(USER_AGENT, "personal cli tool")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let tags: HashMap<String, String> = response
        .into_iter()
        .map(|a| (a.antecedent_name, a.consequent_name))
        .collect();

    for item in include_tag.iter_mut() {
        if let Some(a) = tags.get(item) {
            info!("Replacing {} to {}", item, a);
            *item = a.clone();
        }
    }

    for item in exclude_tag.iter_mut() {
        if let Some(a) = tags.get(item) {
            info!("Replacing {} to {}", item, a);
            *item = a.clone();
        }
    }

    if let Some(a) = _check_duplicate(&exclude_tag, &include_tag) {
        let error_msg = format!(
            "{} is found in both Include and Exclude!",
            a.into_iter().collect::<Vec<String>>().join(",")
        );

        error!("{}", error_msg);
        return Err(error_msg.into());
    }

    info!("Tag aliases normalized and validated successfully");
    Ok((include_tag.clone(), exclude_tag.clone()))
}

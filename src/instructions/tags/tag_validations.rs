use std::collections::HashMap;
use std::collections::HashSet;
use std::iter::chain;

use crate::types::App;
use reqwest::Client;
use reqwest::header::USER_AGENT;
use serde::{Deserialize, Serialize};
use tracing::{error, info, warn};

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
struct Response {
    name: String,
    post_count: i32,
}

fn _check_valid(data: &App, tag_list: HashMap<String, i32>) -> Result<(), Box<dyn std::error::Error>> {
    let mut invalid_tag_include: HashSet<String> = data
        .include_tag
        .iter()
        .cloned()
        .collect();

    let mut invalid_tag_exclude: HashSet<String> = data
        .exclude_tag
        .iter()
        .cloned()
        .collect();

    for (key, value) in tag_list.iter() {
        if invalid_tag_include.contains(key) {
            if *value > 5 {
                invalid_tag_include.remove(key);
            }
            if *value <= 5 && *value != 0 {
                warn!(
                    "Tag \"{}\" only has {} post(s); combining tags may yield 0 results",
                    key, value
                );
                invalid_tag_include.remove(key);
            }
            if *value == 0 {
                error!(
                    "Tag \"{}\" is valid but doesn't have any posts!",
                    key
                );
                return Err((format!(
                    "Tag \"{}\" is valid but doesn't have any posts!",
                    key
                ))
                .into());
            }
        }

        if invalid_tag_exclude.contains(key) {
            if *value > 5 || *value <= 5 && *value != 0 {
                invalid_tag_exclude.remove(key);
            }
            if *value == 0 {
                warn!(
                    "Tag \"{}\" is valid but doesn't have any posts.",
                    key
                );
                invalid_tag_exclude.remove(key);
            }
        }
    }

    if !invalid_tag_include.is_empty() || !invalid_tag_exclude.is_empty() {
        // if theres a typo or something then danbooru will not return the post
        let invalid_count: i32 = (invalid_tag_include.len() + invalid_tag_exclude.len()).try_into()?;

        let error_msg_invalid = format!(
            "Tag {} isn't valid! (There are {} invalid tag(s))",
            chain(invalid_tag_include, invalid_tag_exclude)
                .into_iter()
                .map(|a| format!("\"{}\"", a))
                .collect::<Vec<String>>()
                .join(", "),
            invalid_count,
        );

        error!("{}", error_msg_invalid);
        return Err("error tags not found or have no posts".into());
    }

    Ok(())
}

pub async fn tags_validations(data: &App, client: &Client) -> Result<(), Box<dyn std::error::Error>> {
    let mut temp = String::default();
    if !data.exclude_tag.is_empty() {
        temp = format!(",{}", data.exclude_tag.join(","))
    }

    let request_url = format!(
        "https://danbooru.donmai.us/tags.json?search[name_comma]={}{}&only=name, post_count",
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

    let tag_list: HashMap<String, i32> = response
        .into_iter()
        .fold(HashMap::default(), |mut acc, c| {
            acc.insert(c.name, c.post_count);
            acc
        });

    let _ = _check_valid(data, tag_list)?;

    info!("Validate tags successfully!");
    Ok(())
}

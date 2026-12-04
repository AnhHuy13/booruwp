use std::collections::HashMap;
use std::collections::HashSet;
use std::iter::chain;

use reqwest::Client;
use reqwest::header::USER_AGENT;
use serde::{Deserialize, Serialize};
use tracing::{error, info, warn};

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
struct Response {
    name: String,
    post_count: u32,
}

fn _check_valid(
    include_tag: &Vec<String>,
    exclude_tag: &Vec<String>,
    tag_list: &HashMap<String, u32>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut invalid_tag_include: HashSet<String> = include_tag.iter().cloned().collect();
    let mut invalid_tag_exclude: HashSet<String> = exclude_tag.iter().cloned().collect();

    for (key, value) in tag_list.iter() {
        if invalid_tag_include.contains(key) {
            if *value > 5 {
                invalid_tag_include.remove(key);
            }
            if *value <= 5 && *value != 0 {
                warn!(
                    "Tag \"{}\" in Include list only has {} post(s); combining tags may get 0 results",
                    key, value
                );
                invalid_tag_include.remove(key);
            }
            if *value == 0 {
                let err_msg = format!(
                    "Tag \"{}\" in Include list is valid but doesn't have any posts!",
                    key
                );
                error!("{}", err_msg);
                return Err(err_msg.into());
            }
        }

        if invalid_tag_exclude.contains(key) {
            if *value > 5 || *value <= 5 && *value != 0 {
                invalid_tag_exclude.remove(key);
            }
            if *value == 0 {
                warn!(
                    "Tag \"{}\" in Exclude tag list is valid but doesn't have any posts, excluding it will make no changes",
                    key
                );
                invalid_tag_exclude.remove(key);
            }
        }
    }

    if !invalid_tag_include.is_empty() || !invalid_tag_exclude.is_empty() {
        // if theres a typo or something then danbooru will not return the post
        let invalid_count: i32 =
            (invalid_tag_include.len() + invalid_tag_exclude.len()).try_into()?;

        let error_msg_invalid = format!(
            "Tag {} aren't valid! (There are {} invalid tag(s))",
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

/// Return: HashMap of tags count, which will be used for simple_fetch.rs
///
/// Does not affect the Data, so it is a void function
pub async fn tags_validations(
    include_tag: &Vec<String>,
    exclude_tag: &Vec<String>,
    client: &Client,
) -> Result<HashMap<String, u32>, Box<dyn std::error::Error>> {
    let mut temp = String::default();
    if !exclude_tag.is_empty() {
        temp = format!(",{}", exclude_tag.join(","))
    }

    let request_url = format!(
        "https://danbooru.donmai.us/tags.json?search[name_comma]={}{}&only=name,post_count&limit=1000",
        include_tag.join(","),
        temp
    );

    let response: Vec<Response> = client
        .get(request_url)
        .header(USER_AGENT, "personal cli tool")
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let tag_list: HashMap<String, u32> =
        response.into_iter().fold(HashMap::default(), |mut acc, c| {
            acc.insert(c.name, c.post_count);
            acc
        });

    let _ = _check_valid(&include_tag, &exclude_tag, &tag_list)?;

    let tag_list: HashMap<String, u32> = tag_list
        .into_iter()
        .filter(|a| a.1 > 0)
        .filter(|(tag, _)| !exclude_tag.contains(tag))
        .collect();

    info!("Validate tags successfully!");

    Ok(tag_list)
}

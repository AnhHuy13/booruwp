use std::collections::HashMap;

use crate::app::instructions::fetch::fetch::fetch_posts;
use crate::app::instructions::fetch::max_posts::max_id;
use crate::app::instructions::tags::{tag_aliases, tag_validations, tags_implications};
use crate::app::types::types_main::{App, Config};
use reqwest::Client;
use tracing::debug;

async fn _check_tags(
    data: &mut App,
    client: &Client,
) -> Result<HashMap<String, u32>, Box<dyn std::error::Error>> {
    debug!("Checking tag aliases...");
    let tag_aliases = match tag_aliases::tag_aliases(data, &client).await {
        Ok(a) => a,
        Err(err) => {
            return Err(err);
        }
    };

    debug!("Checking tag validations...");
    let tag_validation = match tag_validations::tags_validations(&tag_aliases, &client).await {
        Ok(a) => a,
        Err(err) => {
            return Err(err);
        }
    };

    debug!("Checking tag implications...");
    let _tags_implications = match tags_implications::tags_implications(&tag_aliases, &client).await
    {
        Ok(a) => a,
        Err(err) => {
            return Err(err);
        }
    };
    Ok(tag_validation)
}

pub async fn danbooru_workflow(
    data: &mut App,
    config: &mut Config,
) -> Result<(), Box<dyn std::error::Error>> {
    //
    // tag_aliases ===> tag_validations ===> tag_implications
    //

    let client = reqwest::Client::new();
    let mut tag_count_list: HashMap<String, u32> = HashMap::new();
    let mut max_post_id: u32 = 0;

    if config.is_check_tag {
        (tag_count_list, max_post_id) =
            tokio::try_join!(_check_tags(data, &client), max_id(client.clone(), 1000))?;
    }

    let _ = fetch_posts(data, tag_count_list, max_post_id, &client).await?;

    Ok(())
}

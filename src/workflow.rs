use std::collections::HashMap;

use crate::app::instructions::fetch::fetch::fetch_posts;
use crate::app::instructions::fetch::fetch_image::{fetch_image, generate_file_name};
use crate::app::instructions::fetch::max_posts::max_id;
use crate::app::instructions::sys::wallpaper::set_as_wallpaper;
use crate::app::instructions::tags::{tag_aliases, tag_validations, tags_implications};
use crate::app::types::types_main::{App, Config};
use reqwest::Client;
use tracing::{debug, error, info};

async fn _check_tags(
    data: &mut App,
    client: &Client,
) -> Result<(App, HashMap<String, u32>), Box<dyn std::error::Error>> {
    debug!("Checking tag aliases...");
    let tag_aliases =
        match tag_aliases::tag_aliases(data.include_tag.clone(), data.exclude_tag.clone(), &client)
            .await
        {
            Ok(a) => a,
            Err(err) => {
                error!("{:?}", err);
                return Err(err);
            }
        };

    debug!("Checking tag validations...");
    let tag_validation =
        match tag_validations::tags_validations(&tag_aliases.0, &tag_aliases.1, &client).await {
            Ok(a) => a,
            Err(err) => {
                error!("{:?}", err);
                return Err(err);
            }
        };

    debug!("Checking tag implications...");
    let _tags_implications =
        match tags_implications::tags_implications(tag_aliases.0, &client).await {
            Ok(a) => a,
            Err(err) => {
                error!("{:?}", err);
                return Err(err);
            }
        };
    Ok((
        App {
            include_tag: _tags_implications,
            exclude_tag: tag_aliases.1,
            ratio: data.ratio.clone(),
            rating: data.rating.clone(),
        },
        tag_validation,
    ))
}

pub async fn danbooru_workflow(
    data: &mut App,
    config: &mut Config,
) -> Result<(), Box<dyn std::error::Error>> {
    //
    // tag_aliases ===> tag_validations ===> tag_implications
    //

    let client = reqwest::Client::new();
    let data_updated;
    let tag_count_list: HashMap<String, u32>;
    let max_post_id: u32;

    ((data_updated, tag_count_list), max_post_id) =
        tokio::try_join!(_check_tags(data, &client), max_id(client.clone(), 1000))?;

    debug!("Fetching posts");
    let link = fetch_posts(&data_updated, tag_count_list, max_post_id, &client).await?;

    let mut output_file = config.output_file.clone();
    let mut is_perserve = true;

    if output_file.trim().is_empty() {
        debug!("output file is empty");
        output_file = match generate_file_name(link.0, &std::env::temp_dir().display().to_string())
        {
            Ok(a) => {
                debug!("gen name file sucessfully");
                a
            }
            Err(error) => {
                error!("{:?}", error);
                return Err(error);
            }
        };
        is_perserve = false;
    }

    debug!("checking is dir or not");
    if let Ok(md) = std::fs::metadata(&output_file) {
        if md.is_dir() {
            debug!("output file is a dir");
            output_file = generate_file_name(link.0, &output_file)?;
            debug!("generate to {}", output_file);
        }
    }

    info!("Fetching image...");
    let _ = fetch_image(link.1, &output_file, client).await?;

    if config.is_wallpaper {
        debug!("is wallpaper: true");
        let wp = set_as_wallpaper(&output_file, config.wallpaper_mode);
        match wp {
            Ok(()) => {
                info!("Set as wallpaper sucessfully!");
                if !is_perserve {
                    debug!("cleaning");
                    std::fs::remove_file(output_file)?;
                }
            }
            Err(a) => {
                error!("{:?}", a);
                return Err(a);
            }
        }
    } else {
        debug!("is wallpaper: false");
        if !is_perserve {
            debug!("cleaning");
            std::fs::remove_file(output_file)?;
        }
    }

    Ok(())
}

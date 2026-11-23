use crate::instructions::tags::{tag_aliases, tag_validations, tags_implications};
use crate::types::App;
use tracing::{debug, info};

pub async fn danbooru_workflow(data: &mut App) -> Result<(), Box<dyn std::error::Error>> {
    //
    // tag_aliases ===> tag_validations ===> tag_implications
    //
    let client = reqwest::Client::new();
    debug!("Checking tag aliases...");
    let tag_aliases = match tag_aliases::tag_aliases(data, &client).await {
        Ok(a) => a,
        Err(err) => {
            return Err(err);
        }
    };

    debug!("Checking tag validations...");
    let tag_validation = match tag_validations::tags_validations(&tag_aliases, &client).await {
        Ok(_) => &tag_aliases,
        Err(err) => {
            return Err(err);
        }
    };

    debug!("Checking tag implications...");
    let tags_implications = match tags_implications::tags_implications(&tag_validation, &client).await {
        Ok(a) => a,
        Err(err) => {
            return Err(err);
        }
    };
    Ok(())
}

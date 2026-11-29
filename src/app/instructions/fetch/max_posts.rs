use reqwest::Client;
use reqwest::header::USER_AGENT;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
struct Id {
    id: u32,
}

pub async fn max_id(client: Client, default_id: u32) -> Result<u32, Box<dyn std::error::Error>> {
    let request_url = "https://danbooru.donmai.us/posts.json?limit=1&only=id";

    let response: Vec<Id> = async {
        client
            .get(request_url)
            .header(USER_AGENT, "curl/7.81.0")
            .send()
            .await?
            .error_for_status()?
            .json::<Vec<Id>>()
            .await
    }
    .await
    .unwrap_or(vec![Id { id: default_id }]);

    let a = response.get(0);
    let a = match &a {
        Some(a) => a.id,
        None => default_id,
    };

    Ok(a)
}

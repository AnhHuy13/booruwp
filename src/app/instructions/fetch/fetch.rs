use crate::app::instructions::fetch::simple_fetch::{FetchResult, fetch_tags_check};
use crate::app::types::types_main::App;
use crate::pool::RoaringList;
use rand::seq::IteratorRandom;
use reqwest::Client;
use std::collections::HashMap;
use tokio::task::JoinSet;
use tracing::{debug, error, info};

use std::sync::{Arc, Mutex};
use tokio::sync::Semaphore;

fn _find_best_combination(list: HashMap<String, u32>) -> Vec<String> {
    let mut a: Vec<(String, u32)> = list.into_iter().collect();
    a.sort_by_key(|x| x.1);
    a.truncate(2);
    return a.into_iter().map(|(s, _)| s).collect();
}

fn _divide_evenly(max: u32, segment: u32) -> Option<Vec<u32>> {
    if segment == 0 || max == 0 || segment > max {
        return None;
    }

    let base = max / segment;
    let mut result: Vec<u32> = Vec::new();

    let mut start;
    let mut end = base;

    for _ in 1..segment {
        start = end;
        result.push(start);
        end = start + base;
    }

    Some(result)
}
pub async fn fetch_posts(
    data: &App,
    tag_count_list: HashMap<String, u32>,
    all_total_posts: u32,
    client: &Client,
) -> Result<(u32, String), Box<dyn std::error::Error>> {
    let divide_result = match _divide_evenly(all_total_posts, 4) {
        Some(a) => a,
        None => return Err("error divide evenly".into()),
    };

    let weights = vec![1, 3, 5, 7];
    let low_combination = _find_best_combination(tag_count_list);

    debug!("Choose: {:?} combination", low_combination);

    let mask = RoaringList::new(all_total_posts, divide_result.as_slice(), weights)?;

    let sem = Arc::new(Semaphore::new(3));
    let data = Arc::new(data.clone());
    let mut set = JoinSet::new();
    let mask = Arc::new(Mutex::new(mask));
    let low_combination = Arc::new(low_combination);

    let retry = 20;

    info!("Running network tasks to take the post...");

    for _ in 0..retry {
        let client = client.clone();
        let mask = mask.clone();
        let low_combination = low_combination.clone();
        let data = data.clone();
        let sem = sem.clone();

        set.spawn(async move {
            let _permit = sem.acquire_owned().await?;

            let before_id = match mask.lock().unwrap().randomize() {
                Some(a) => a,
                None => return Err("no more candidate".into()),
            };

            let res = fetch_tags_check(
                low_combination.as_slice(),
                &data,
                before_id,
                all_total_posts,
                &client,
            )
            .await?;

            let responses = match res {
                FetchResult::Found(response) => response
                    .into_iter()
                    .filter(|a| a.file_url.is_some())
                    .choose(&mut rand::rng()),
                FetchResult::NotFound(not_found_res) => {
                    {
                        let mut m = mask.lock().map_err(|_| "mutex error!")?;
                        let id_chosen = not_found_res.id_chose;
                        if let Some(last_id) = not_found_res.last_id {
                            m.punch(last_id..=id_chosen);
                        };
                        if let Some(after_id) = not_found_res.after_id {
                            m.punch(id_chosen..=after_id);
                        };
                    }
                    None
                }
            };

            return Ok::<_, Box<dyn std::error::Error + Send + Sync>>((before_id, responses));
        });
    }

    while let Some(res) = set.join_next().await {
        match res {
            Ok(Ok((_, Some(found_responses)))) => {
                info!("ID of the target post is {}", found_responses.id);
                debug!("{:?}", found_responses);
                let link = found_responses.file_url.unwrap_or_default();
                return Ok((found_responses.id, link));
            }
            Ok(Ok((_, None))) => {
                continue;
            }
            Ok(Err(e)) => {
                error!("{:?}", e);
            }
            Err(e) => {
                error!("{:?}", e);
            }
        }
    }

    Ok((0, String::new()))
}

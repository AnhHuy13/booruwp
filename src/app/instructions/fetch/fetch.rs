use crate::app::instructions::fetch::simple_fetch::{FetchResult, fetch_tags_simple};
use crate::app::types::types_main::App;
use crate::pool::RoaringList;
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
) -> Result<String, Box<dyn std::error::Error>> {
    let a = match _divide_evenly(all_total_posts, 4) {
        Some(a) => a,
        None => return Err("error divide evenly".into()),
    };

    let weights = vec![1, 3, 5, 7];
    let low_combination = _find_best_combination(tag_count_list);

    info!("Choose: {:?} combination", low_combination);

    let mask = RoaringList::new(all_total_posts, a.as_slice(), weights)?;

    let sem = Arc::new(Semaphore::new(3));
    let data = Arc::new(data.clone());
    let mut set = JoinSet::new();
    let mask = Arc::new(Mutex::new(mask));

    let retry = 20;

    for _ in 0..retry {
        let mask = mask.clone();
        let data = data.clone();
        let low_combination = low_combination.clone();
        let client = client.clone();
        let sem = sem.clone();

        set.spawn(async move {
            let _permit = sem.clone().acquire_owned().await?;

            let before_id = match mask.lock().unwrap().randomize() {
                Some(a) => a,
                None => return Err("no more candidate".into()),
            };

            let res =
                fetch_tags_simple(low_combination.as_slice(), &data, before_id, &client).await?;

            let responses = match res {
                FetchResult::Found(response, _, _) => Some(response),
                FetchResult::NotFound(last, before) => {
                    mask.lock().unwrap().punch(last..=before);
                    None
                }
            };

            return Ok::<_, Box<dyn std::error::Error + Send + Sync>>((before_id, responses));
        });
    }

    while let Some(res) = set.join_next().await {
        match res {
            Ok(Ok((before_id, Some(found_responses)))) => {
                info!("FOUND at before_id {}", before_id);
                debug!("{:?}", found_responses);
                return Ok(format!("FOUND!!!!!!"));
            }
            Ok(Ok((before_id, None))) => {
                info!("SKIP {} BECAUSE THERES NONE", before_id);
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

    Ok(String::from("link here"))
}

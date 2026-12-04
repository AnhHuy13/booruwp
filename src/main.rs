mod app;
mod pool;
mod workflow;
use crate::app::types::types_args::Args;
use crate::app::types::types_main::{App, Config};
use crate::app::types::types_rating::Rating;
use clap::Parser;
use tracing_subscriber::EnvFilter;

fn normalize_tags(raw: Vec<String>) -> Vec<String> {
    let mut tags: Vec<String> = raw
        .into_iter()
        .flat_map(|s| s.split(',').map(str::to_owned).collect::<Vec<_>>())
        .map(|tag| {
            tag.split_whitespace()
                .collect::<Vec<_>>()
                .join("_")
                .to_lowercase()
        })
        .filter(|tag| !tag.is_empty())
        .collect();

    tags.sort();
    tags.dedup();
    tags
}

#[tokio::main]
async fn main() {
    let level_envfilter = "debug";

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| {
            EnvFilter::new(format!(
                "{}{}",
                level_envfilter, ",reqwest=warn,hyper=warn,h2=warn,rustls=warn"
            ))
        }))
        .with_target(false)
        .compact()
        .init();

    let args = Args::parse();

    let rating = args.rating;
    let rating: String = match Rating::as_booru_tags(&rating) {
        None => String::new(),
        Some(a) => a,
    };

    let mut data = App {
        include_tag: normalize_tags(args.include_tag),
        exclude_tag: normalize_tags(args.exclude_tag),
        rating: rating,
        ratio: args.ratio,
    };
    let mut conf = Config {
        is_wallpaper: args.is_wallpaper,
        output_file: args.output_file,
        wallpaper_mode: args.wallpaper_mode,
    };

    if workflow::danbooru_workflow(&mut data, &mut conf)
        .await
        .is_err()
    {
        std::process::exit(1);
    }
}

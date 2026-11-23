mod instructions;
mod types;
mod workflow;
use crate::types::{App, Args};
use clap::Parser;

#[tokio::main]
async fn main() {
    use tracing_subscriber::EnvFilter;
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with_target(false)
        .compact()
        .init();

    let args = Args::parse();
    let mut data = App {
        include_tag: args
            .include_tag
            .into_iter()
            .map(|a| {
                a.trim()
                    .to_lowercase()
                    .replace(" ", "_")
            })
            .collect(),
        exclude_tag: args
            .exclude_tag
            .into_iter()
            .map(|a| {
                a.trim()
                    .to_lowercase()
                    .replace(" ", "_")
            })
            .collect(),
        rating: args.rating,
    };

    if workflow::danbooru_workflow(&mut data)
        .await
        .is_err()
    {
        std::process::exit(1);
    }
}

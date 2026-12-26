use std::{collections::HashMap, env};
use tracing::debug;
use tracing_subscriber::EnvFilter;

mod search;
mod metadata;
mod downloader;
mod config;
mod context;
mod commands;

use config::{AppConfig, load_config};

use context::{CmdContext, FromContext};

use commands::{search_album, get_album, get_tracklist, search_tag, get_collection, get_collection2};

#[derive(Clone)]
struct MyContext {
    config: AppConfig,
}

register_routes!{ MyContext => {
    ["album", ":name"] => search_album,
    ["album", ":name", "get"] => get_album,
    ["album", ":name", "tracks"] => get_tracklist,
    ["tag", ":name"] => search_tag,
    ["collection", ":id"] => get_collection,
    ["collection2", ":name"] => get_collection2,
}}

fn prepare_debug(config: &AppConfig) {
    let level = if config.debug { "debug" } else { "info" };
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
    EnvFilter::new(format!("warn,{}={level}", env!("CARGO_CRATE_NAME")))
});
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .init();
}

fn main() {
    let config = match load_config() {
        Ok(config) => config,
        _ => AppConfig { music_dir: String::from("."), debug: false, credentials: None }
    };
    prepare_debug(&config);


    debug!("{config:?}");

    let argv: Vec<String> = env::args().collect();
    debug!("{argv:?}");

    let path: Vec<&str> = argv[1..]
        .iter()
        .map(|s| s.as_ref())
        .collect();
    let path = path.as_slice();
    debug!("{path:?}");

    let mut ctx = CmdContext {
        args: HashMap::new(),
        flags: HashMap::new(),
        state: MyContext {
            config: config
        }
    };

    if !route_and_dispatch(&path, &mut ctx) {
        println!("Route not found");
    }

}

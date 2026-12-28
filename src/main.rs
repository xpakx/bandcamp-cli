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

define_args! {
    pub Name => ":name";
    pub Id: u32 => ":id";
    pub DashedName: String => ":name", |n: &str| n.replace(' ', "-");
}

fn prepare_debug(config: &AppConfig) {
    let level = if config.debug { "debug" } else { "info" };
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
    EnvFilter::new(format!("warn,{}={level}", env!("CARGO_CRATE_NAME")))
});
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .init();
}

fn generate_context(config: AppConfig) -> CmdContext<MyContext> {
    let argv: Vec<String> = env::args().collect();
    debug!("{argv:?}");

    CmdContext {
        args: HashMap::new(),
        flags: HashMap::new(),
        state: MyContext {
            config: config
        }
    }
}

fn main() {
    let config = load_config();
    prepare_debug(&config);


    debug!("{config:?}");
    let mut ctx = generate_context(config);

    let argv: Vec<String> = env::args().collect();
    let path: Vec<&str> = argv[1..]
        .iter()
        .map(|s| s.as_ref())
        .collect();
    let path = path.as_slice();
    debug!("{path:?}");

    if !route_and_dispatch(&path, &mut ctx) {
        println!("Route not found");
    }

}

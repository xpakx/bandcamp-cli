use std::{collections::HashMap, env};

mod search;
mod metadata;
mod downloader;
mod config;
mod context;
mod commands;

use config::{AppConfig, load_config};

use context::{CmdContext, FromContext, Handler};

use commands::{search_album, get_album, get_tracklist, search_tag, get_collection, get_collection2};


pub fn run<Args, H>(handler: H, ctx: &CmdContext) 
    where 
        H: Handler<Args>
{
    handler.call(ctx);
}

register_routes! {
    ["album", ":name"] => search_album,
    ["album", ":name", "get"] => get_album,
    ["album", ":name", "tracks"] => get_tracklist,
    ["tag", ":name"] => search_tag,
    ["collection", ":id"] => get_collection,
    ["collection2", ":name"] => get_collection2,
}

fn main() {
    let config = match load_config() {
        Ok(config) => config,
        _ => AppConfig { music_dir: String::from("."), debug: false, credentials: None }
    };
    if config.debug {println!("{config:?}");}

    let argv: Vec<String> = env::args().collect();
    if config.debug {println!("{argv:?}");}

    let path: Vec<&str> = argv[1..]
        .iter()
        .map(|s| s.as_ref())
        .collect();
    let path = path.as_slice();
    if config.debug {println!("{path:?}");}

    let mut ctx = CmdContext {
        args: HashMap::new(),
        flags: HashMap::new(),
        config: config,
    };

    if !route_and_dispatch(&path, &mut ctx) {
        println!("Route not found");
    }

}

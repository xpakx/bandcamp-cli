use std::{collections::HashMap, env, path::Path};
use url::Url;

mod search;
mod metadata;
mod downloader;
mod config;
mod context;

use search::{search_bandcamp_api, SearchResult};
use metadata::extract_album;
use config::{AppConfig, load_config, MusicDir};

use context::{CmdContext, FromContext, Handler};

pub struct Name(pub String);
impl FromContext for Name {
    fn extract(ctx: &CmdContext) -> Self {
        Name(ctx.args.get(":name").cloned().unwrap_or_default())
    }
}


fn test_path() {
    println!("Test path");
}


fn search_album(Name(name): Name) {
    match search_bandcamp_api(&name) {
        Ok(data) => {
            println!("Response has {} results", data.auto.results.len());

            for item in data.auto.results {
                match item {
                    SearchResult::Band { id, name } => {
                        println!("Band ({id}): {name}");
                    }
                    SearchResult::Album { id, band_id, name, band_name, item_url_path } => {
                        println!("Album ({id}): {name} by {band_name} ({band_id})\n{item_url_path}");
                    }
                    SearchResult::Other => {}
               }
            }
        },
        Err(err) => eprintln!("Search failed for {name}: {err}"),
    }
}


pub fn is_valid_http_url(input: &str) -> bool {
    let Ok(url) = Url::parse(input.trim()) else {
        return false;
    };

    matches!(url.scheme(), "http" | "https") && url.has_host()
}


fn get_album(Name(name): Name, MusicDir(music_dir): MusicDir) {
    if is_valid_http_url(&name) {
        _ = extract_album(&name, &music_dir);
        return
    }

    match search_bandcamp_api(&name) {
        Ok(data) => {
            let first_album = data
                .auto
                .results
                .into_iter()
                .find(|item| matches!(item, SearchResult::Album { .. }));

            match first_album {
                Some(SearchResult::Album {id, band_id, name, band_name, item_url_path}) => {
                    println!("Album ({id}): {name} by {band_name} ({band_id})\n{item_url_path}");
                    _ = extract_album(&item_url_path, &music_dir);
                }
                _ => println!("No album found for {name}"),
            }
        }
        Err(err) => eprintln!("Search failed for {name}: {err}"),
    }
}


pub fn run<Args, H>(handler: H, ctx: &CmdContext) 
    where 
        H: Handler<Args>
{
    handler.call(ctx);
}

register_routes! {
    ["test"] => test_path,
    ["album", ":name"] => search_album,
    ["album", ":name", "get"] => get_album,
}

fn main() {
    println!("CLI Tool");
    let config = match load_config(Path::new("config.json")) {
        Ok(config) => config,
        _ => AppConfig { music_dir: String::from("."), debug: false }
    };
    println!("{config:?}");

    let argv: Vec<String> = env::args().collect();
    println!("{argv:?}");

    let path: Vec<&str> = argv[1..]
        .iter()
        .map(|s| s.as_ref())
        .collect();
    let path = path.as_slice();
    println!("{path:?}");

    let mut ctx = CmdContext {
        args: HashMap::new(),
        flags: HashMap::new(),
        config: config,
    };

    if !route_and_dispatch(&path, &mut ctx) {
        println!("Route not found");
    }

}

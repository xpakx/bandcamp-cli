use std::{collections::HashMap, env, path::Path};
use url::Url;

mod search;
mod metadata;
mod downloader;
mod config;
use search::{search_bandcamp_api, SearchResult};
use metadata::extract_album;
use config::AppConfig;

use crate::config::load_config;

pub struct CmdContext {
    pub args: HashMap<String, String>,
    pub flags: HashMap<String, Option<String>>,
    pub config: AppConfig,
}

pub trait FromContext: Sized {
    fn extract(ctx: &CmdContext) -> Self;
}

pub struct Name(pub String);
impl FromContext for Name {
    fn extract(ctx: &CmdContext) -> Self {
        Name(ctx.args.get(":name").cloned().unwrap_or_default())
    }
}

pub trait Handler<Args> {
    fn call(self, ctx: &CmdContext);
}

impl<F> Handler<()> for F
where
    F: Fn(),
{
    fn call(self, _ctx: &CmdContext) {
        (self)();
    }
}

impl<F, A> Handler<(A,)> for F
where
    F: Fn(A),
    A: FromContext,
{
    fn call(self, ctx: &CmdContext) {
        (self)(A::extract(ctx));
    }
}

impl<F, A, B> Handler<(A, B)> for F
where
    F: Fn(A, B),
    A: FromContext,
    B: FromContext,
{
    fn call(self, ctx: &CmdContext) {
        (self)(A::extract(ctx), B::extract(ctx));
    }
}

impl<F, A, B, C> Handler<(A, B, C)> for F
where
    F: Fn(A, B, C),
    A: FromContext,
    B: FromContext,
    C: FromContext,
{
    fn call(self, ctx: &CmdContext) {
        (self)(A::extract(ctx), B::extract(ctx), C::extract(ctx));
    }
}

impl<F, A, B, C, D> Handler<(A, B, C, D)> for F
where
    F: Fn(A, B, C, D),
    A: FromContext,
    B: FromContext,
    C: FromContext,
    D: FromContext,
{
    fn call(self, ctx: &CmdContext) {
        (self)(
            A::extract(ctx),
            B::extract(ctx),
            C::extract(ctx),
            D::extract(ctx)
        );
    }
}

impl<F, A, B, C, D, E> Handler<(A, B, C, D, E)> for F
where
    F: Fn(A, B, C, D, E),
    A: FromContext,
    B: FromContext,
    C: FromContext,
    D: FromContext,
    E: FromContext,
{
    fn call(self, ctx: &CmdContext) {
        (self)(
            A::extract(ctx),
            B::extract(ctx),
            C::extract(ctx),
            D::extract(ctx),
            E::extract(ctx)
        );
    }
}

impl<F, A, B, C, D, E, G> Handler<(A, B, C, D, E, G)> for F
where
    F: Fn(A, B, C, D, E, G),
    A: FromContext,
    B: FromContext,
    C: FromContext,
    D: FromContext,
    E: FromContext,
    G: FromContext,
{
    fn call(self, ctx: &CmdContext) {
        (self)(
            A::extract(ctx),
            B::extract(ctx),
            C::extract(ctx),
            D::extract(ctx),
            E::extract(ctx),
            G::extract(ctx)
        );
    }
}

impl<F, A, B, C, D, E, G, H> Handler<(A, B, C, D, E, G, H)> for F
where
    F: Fn(A, B, C, D, E, G, H),
    A: FromContext,
    B: FromContext,
    C: FromContext,
    D: FromContext,
    E: FromContext,
    G: FromContext,
    H: FromContext,
{
    fn call(self, ctx: &CmdContext) {
        (self)(
            A::extract(ctx),
            B::extract(ctx),
            C::extract(ctx),
            D::extract(ctx),
            E::extract(ctx),
            G::extract(ctx),
            H::extract(ctx)
        );
    }
}

impl<F, A, B, C, D, E, G, H, I> Handler<(A, B, C, D, E, G, H, I)> for F
where
    F: Fn(A, B, C, D, E, G, H, I),
    A: FromContext,
    B: FromContext,
    C: FromContext,
    D: FromContext,
    E: FromContext,
    G: FromContext,
    H: FromContext,
    I: FromContext,
{
    fn call(self, ctx: &CmdContext) {
        (self)(
            A::extract(ctx),
            B::extract(ctx),
            C::extract(ctx),
            D::extract(ctx),
            E::extract(ctx),
            G::extract(ctx),
            H::extract(ctx),
            I::extract(ctx)
        );
    }
}


fn run<Args, H>(handler: H, ctx: &CmdContext) 
    where 
        H: Handler<Args>
{
    handler.call(ctx);
}

macro_rules! register_routes {
    ($([$($seg:literal),*] => $function:ident),* $(,)?) => {
        fn route_and_dispatch(path: &[&str], ctx: &mut CmdContext) -> bool {
            $(
                {
                    let expected_route = [$($seg),*];
                    
                    if path.len() == expected_route.len() {
                        let mut matched = true;
                        let mut captured_args = HashMap::new();
                        
                        for (i, &actual_segment) in path.iter().enumerate() {
                            let expected_pattern = expected_route[i];
                            
                            if expected_pattern.starts_with(':') {
                                captured_args.insert(expected_pattern.to_string(), actual_segment.to_string());
                            } else if expected_pattern != actual_segment {
                                matched = false;
                                break;
                            }
                        }
                        
                        if matched {
                            ctx.args.extend(captured_args);
                            run($function, ctx);
                            return true;
                        }
                    }
                }
            )*
            false
        }
    };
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


fn get_album(Name(name): Name, config: AppConfig) {
    if is_valid_http_url(&name) {
        _ = extract_album(&name, &config.music_dir);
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
                    _ = extract_album(&item_url_path, &config.music_dir);
                }
                _ => println!("No album found for {name}"),
            }
        }
        Err(err) => eprintln!("Search failed for {name}: {err}"),
    }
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

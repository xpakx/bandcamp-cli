use core::option::Option::None;
use std::{collections::HashMap, env};
use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::error::Error;

pub struct CmdContext {
    pub args: HashMap<String, String>,
    pub flags: HashMap<String, Option<String>>,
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


#[derive(Serialize)]
struct SearchRequest<'a> {
    search_text: &'a str,
    search_filter: &'a str,
    full_page: bool,
    fan_id: Option<&'a str>,
}

#[derive(Deserialize, Debug)]
pub struct SearchTag {
    pub count: u32,
}


#[derive(Deserialize, Debug)]
#[serde(tag = "type")]
pub enum SearchResult {
    #[serde(rename = "b")]
    Band {
        id: u32,
        name: String,
    },
    #[serde(rename = "a")]
    Album {
        id: u32,
        band_id: u32,
        name: String,
        band_name: String,
        item_url_path: String,
    },
    #[serde(other)]
    Other,
}

#[derive(Deserialize, Debug)]
pub struct SearchResults {
    pub results: Vec<SearchResult>,
    pub time_ms: u32,
    pub stat_params_for_tag: String,
}

#[derive(Deserialize, Debug)]
pub struct SearchResponse {
    pub tag: SearchTag,
    pub auto: SearchResults,
}

fn search_bandcamp_api(name: &str) -> Result<SearchResponse, Box<dyn Error>> {
    let client = Client::builder()
        .user_agent("Mozilla/5.0")
        .build()?;

    let payload = SearchRequest{
        search_text: name,
        search_filter: "",
        full_page: false,
        fan_id: None,
    };

    let resp = client
        .post("https://bandcamp.com/api/bcsearch_public_api/1/autocomplete_elastic")
        .header("Referer", "https://bandcamp.com/")
        .header("Origin", "https://bandcamp.com")
        .json(&payload)
        .send()?
        .error_for_status()?
        .json::<SearchResponse>()?;

    Ok(resp)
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


register_routes! {
    ["test"] => test_path,
    ["album", ":name"] => search_album,
}

fn main() {
    println!("CLI Tool");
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
    };

    if !route_and_dispatch(&path, &mut ctx) {
        println!("Route not found");
    }

}

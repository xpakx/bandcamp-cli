use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::error::Error;

use crate::context::{CmdContext, FromContext};


#[derive(Serialize)]
struct SearchRequest<'a> {
    search_text: &'a str,
    search_filter: &'a str,
    full_page: bool,
    fan_id: Option<&'a str>,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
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
#[allow(dead_code)]
pub struct SearchResults {
    pub results: Vec<SearchResult>,
    pub time_ms: u32,
    pub stat_params_for_tag: String,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
pub struct SearchResponse {
    pub tag: SearchTag,
    pub auto: SearchResults,
}

pub fn search_bandcamp_api(name: &str) -> Result<SearchResponse, Box<dyn Error>> {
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


#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
#[allow(dead_code)]
pub enum ResultSlice {
    Top,
    New,
    Rand,
}

impl FromContext for ResultSlice {
    fn extract(ctx: &CmdContext) -> Self {
        let flag = ctx.flags.get("--slice").cloned().unwrap_or_default();
        match flag {
            Some(value) => {
                if value == "top" {
                    return ResultSlice::Top
                }
                if value == "rand" {
                    return ResultSlice::Rand
                }
                ResultSlice::New
            }
            _ => ResultSlice::New
        }
    }
}


#[derive(Serialize)]
struct TagRequest<'a> {
    category_id: u32,
    cursor: &'a str,
    followed_bands: bool,
    geoname_id: u32,
    include_result_types: Vec<&'a str>,
    size: u32,
    slice: ResultSlice,
    tag_norm_names: Vec<&'a str>,
    time_facet_id: Option<&'a str>,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
struct TagResult {
    item_id: u32,
    title: String,
    item_url: String,
    band_name: String,
    release_date: String,
    track_count: u32,
}

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
struct TagResponse {
    results: Vec<TagResult>,
    result_count: u32,
    batch_result_count: u32,
    discover_spec_id: u32,
    is_following_discover_spec: Option<bool>,
    cursor: String,
}

pub fn search_bandcamp_tag(tag: &str) -> Result<(), Box<dyn Error>> {
    let url = "https://bandcamp.com/api/discover/1/discover_web";
    let client = Client::builder()
        .user_agent("Mozilla/5.0")
        .build()?;

    let payload = TagRequest{
        category_id: 0,
        cursor: "*",
        followed_bands: false,
        geoname_id: 0,
        size: 24,
        slice: ResultSlice::New,
        time_facet_id: None,
        tag_norm_names: vec![tag],
        include_result_types: vec!["a"],
    };


    let resp = client
        .post(url)
        .header("Referer", "https://bandcamp.com/")
        .header("Origin", "https://bandcamp.com")
        .json(&payload)
        .send()?
        .error_for_status()?
        .json::<TagResponse>()?;

    for album in resp.results {
        println!("{} - {}", album.band_name, album.title);
    }

    Ok(())
}

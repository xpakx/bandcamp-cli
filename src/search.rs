use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, error::Error};
use scraper::{Html, Selector};
use tracing::debug;

use crate::{MyContext, context::{CmdContext, FromContext}};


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

impl FromContext<MyContext> for ResultSlice {
    fn extract(ctx: &CmdContext<MyContext>) -> Self {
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

#[derive(Serialize)]
struct CollectionRequest<'a> {
    count: u32,
    fan_id: u32,
    older_than_token: &'a str,
}


#[derive(Deserialize, Debug)]
#[serde(tag = "item_type")]
#[allow(dead_code)]
pub enum CollectionResult {
    #[serde(rename = "album")]
    Album {
        item_id: u32,
        item_title: String,
        item_url: String,
        added: String,
        band_name: String,
        band_id: u32,
        album_id: u32,
    },
    #[serde(other)]
    Other,
}

#[derive(Deserialize, Debug)]
#[allow(dead_code)]
struct CollectionResponse {
    items: Vec<CollectionResult>,
    more_available: bool,
    last_token: Option<String>,
}

pub fn get_bandcamp_collection(fan_id: u32, last_token: &str) -> Result<(), Box<dyn Error>> {
    let url = "https://bandcamp.com/api/fancollection/1/collection_items";
    let client = Client::builder()
        .user_agent("Mozilla/5.0")
        .build()?;

    let payload = CollectionRequest{
        count: 20,
        fan_id: fan_id,
        older_than_token: last_token,
    };


    let resp = client
        .post(url)
        .header("Referer", "https://bandcamp.com/")
        .header("Origin", "https://bandcamp.com")
        .json(&payload)
        .send()?
        .error_for_status()?
        .json::<CollectionResponse>()?;

    for album in resp.items {
        match album {
            CollectionResult::Album {band_name, item_title, ..} => println!("{} - {}", band_name, item_title),
            _ => ()
        }
    }

    Ok(())
}


#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct CollectionDetailsData {
    pub last_token: String,
}


#[derive(Deserialize, Debug)]
#[serde(tag = "item_type")]
#[allow(dead_code)]
pub enum CollectionSiteResult {
    #[serde(rename = "album")]
    Album {
        item_id: u32,
        item_title: String,
        item_url: String,
        band_name: String,
        band_id: u32,
        album_id: u32,
    },
    #[serde(other)]
    Other,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct CollectionTracklistData {
    pub collection: HashMap<String, CollectionSiteResult>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct CollectionData {
    pub collection_data: CollectionDetailsData,
    pub item_cache: CollectionTracklistData,
}

pub fn extract_collection(username: &str) -> Result<(), Box<dyn Error>> {
    let url = format!("https://bandcamp.com/{username}");
    let client = Client::builder()
        .user_agent("Mozilla/5.0")
        .build()?;

    let html = client
        .get(url)
        .send()?
        .error_for_status()?
        .text()?;

    let document = Html::parse_document(&html);
    let selector = Selector::parse("#pagedata[data-blob]")
        .expect("valid CSS selector");

    let Some(element) = document.select(&selector).next() else {
        return Ok(());
    };

    let Some(raw_json) = element
        .attr("data-blob")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        else {
            return Ok(());
        };
        debug!("{raw_json:?}");

        let data: CollectionData = serde_json::from_str(raw_json).unwrap();
        debug!("{data:?}");

        for album in data.item_cache.collection.values() {
            match album {
                CollectionSiteResult::Album {band_name, item_title, ..} => println!("{} - {}", band_name, item_title),
                _ => ()
            }
        }

        Ok(())
}

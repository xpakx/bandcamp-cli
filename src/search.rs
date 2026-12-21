use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::error::Error;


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

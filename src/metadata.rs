use reqwest::blocking::Client;
use std::{collections::HashMap, error::Error};
use serde::Deserialize;
use scraper::{Html, Selector};


#[derive(Debug, Deserialize)]
struct AlbumData {
    #[serde(rename = "@id")]
    id: String,
    name: String,
    #[serde(rename = "numTracks")]
    num_tracks: u32,
    image: String,
    keywords: Vec<String>,
    #[serde(rename = "datePublished")]
    date_published: String,
    description: String,
}


#[derive(Debug, Deserialize)]
struct AlbumDataEmbed {
    artist: String,
}


pub fn extract_album(url: &str) -> Result<(), Box<dyn Error>> {
   let client = Client::builder()
        .user_agent("Mozilla/5.0")
        .build()?;

    let html = client
        .get(url)
        .send()?
        .error_for_status()?
        .text()?;

    let album = extract_head_json_ld(&html)?;
    println!("{album:?}");

    let album = extract_data_embed_json(&html)?;
    println!("{album:?}");

    Ok(())
}


fn extract_head_json_ld(html: &str) -> Result<Option<AlbumData>, serde_json::Error> {
    let document = Html::parse_document(html);

    let selector = Selector::parse(r#"head > script[type="application/ld+json"]"#)
        .expect("valid CSS selector");

    let Some(element) = document.select(&selector).next() else {
        return Ok(None);
    };

    let raw_json: String = element.text().collect();
    let trimmed = raw_json.trim();

    serde_json::from_str(trimmed).map(Some)
}

fn extract_data_embed_json(html: &str) -> Result<Option<AlbumDataEmbed>, serde_json::Error> {
    let document = Html::parse_document(html);
    let selector = Selector::parse("script[data-tralbum]")
        .expect("valid CSS selector");

    let Some(element) = document.select(&selector).next() else {
        return Ok(None);
    };

    let Some(raw_json) = element
        .attr("data-tralbum")
        .map(str::trim)
        .filter(|s| !s.is_empty())
    else {
        return Ok(None);
    };

    // println!("{raw_json}");

    serde_json::from_str(raw_json).map(Some)
}

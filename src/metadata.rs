use reqwest::blocking::Client;
use std::error::Error;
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


pub fn extract_album(url: &str) -> Result<(), Box<dyn Error>> {
   let client = Client::builder()
        .user_agent("Mozilla/5.0")
        .build()?;

    let html = client
        .get(url)
        .send()?
        .error_for_status()?
        .text()?;

    let album = extract_head_json_ld(&html);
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

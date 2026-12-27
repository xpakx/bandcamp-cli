use reqwest::blocking::Client;
use std::{collections::HashMap, error::Error};
use serde::Deserialize;
use scraper::{Html, Selector};
use std::fs;
use tracing::debug;

use crate::downloader::{download_image, download_mp3};


#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct AlbumData {
    #[serde(rename = "@id")]
    pub id: String,
    pub name: String,
    #[serde(rename = "numTracks")]
    pub num_tracks: u32,
    pub image: String,
    pub keywords: Vec<String>,
    #[serde(rename = "datePublished")]
    pub date_published: String,
    pub description: String,
}


#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct TrackData {
    pub id: u32,
    pub track_id: u32,
    pub track_num: u32,
    pub title: String,
    pub duration: f32,
    pub file: HashMap<String, String>,
}


#[derive(Debug, Deserialize)]
#[allow(dead_code)]
pub struct CurrentDataEmbed {
    pub title: String,
    pub about: String,
}

#[derive(Debug, Deserialize)]
pub struct AlbumDataEmbed {
    pub artist: String,
    pub trackinfo: Vec<TrackData>,
    pub current: CurrentDataEmbed,
}


pub fn get_album_data(url: &str) -> Result<Option<AlbumDataEmbed>, Box<dyn Error>> {
   let client = Client::builder()
        .user_agent("Mozilla/5.0")
        .build()?;

    let html = client
        .get(url)
        .send()?
        .error_for_status()?
        .text()?;


    let album = extract_data_embed_json(&html)?;
    Ok(album)
}


pub fn extract_album(url: &str, parent_dir: &str) -> Result<(), Box<dyn Error>> {
   let client = Client::builder()
        .user_agent("Mozilla/5.0")
        .build()?;

    let html = client
        .get(url)
        .send()?
        .error_for_status()?
        .text()?;


    let album = extract_data_embed_json(&html)?;
    let album = album.unwrap();
    let album_name = &album.current.title;
    let artist = &album.artist;

    let dir_name = format!("{parent_dir}/{artist} - {album_name}");
    fs::create_dir(&dir_name)?;

    for track in &album.trackinfo {
        let num = track.track_num;
        let name = &track.title;
        println!("{num:02}. {name}");
        _ = download_mp3(&track, &album, parent_dir);
    }

    let album_data = extract_head_json_ld(&html)?;
    let album_data = album_data.unwrap();
    _ = download_image(&album_data.image, &album, parent_dir);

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

    debug!("{raw_json}");

    serde_json::from_str(raw_json).map(Some)
}

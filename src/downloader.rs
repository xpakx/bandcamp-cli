use std::fs::File;
use std::io;
use std::path::PathBuf;
use std::error::Error;

use reqwest::blocking::Client;

use lofty::config::WriteOptions;
use lofty::prelude::*;
use lofty::tag::{Tag, TagType};

use crate::metadata::TrackData;


pub fn download_mp3(track: &TrackData, dir_name: &str) -> Result<(), Box<dyn Error>> {
   let client = Client::builder()
        .user_agent("Mozilla/5.0")
        .build()?;

    let url = track.file.get("mp3-128").unwrap();

    let mut resp = client
        .get(url)
        .send()?
        .error_for_status()?;

    let num = track.track_num;
    let name = &track.title;
    let filename = format!("{num:02}. {name}.mp3");

    let out_path: PathBuf = PathBuf::from(dir_name).join(&filename);
    {
        let mut file = File::create(&out_path)?;
        io::copy(&mut resp, &mut file)?;
    }

    let mut tag = Tag::new(TagType::Id3v2);
    tag.set_title(track.title.clone());
    tag.set_track(track.track_num as u32);

    // TODO
    // tag.set_artist();
    // tag.set_album();

    tag.save_to_path(&out_path, WriteOptions::default())?;

    println!("Saved: {}", out_path.display());
    Ok(())
}

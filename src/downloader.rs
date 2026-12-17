use std::fs::File;
use std::io;
use std::path::PathBuf;
use std::error::Error;

use reqwest::blocking::Client;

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
    let mut file = File::create(&out_path)?;
    io::copy(&mut resp, &mut file)?;

    println!("Saved: {}", out_path.display());
    Ok(())
}

use reqwest::blocking::Client;
use std::error::Error;

pub fn extract_album(url: &str) -> Result<(), Box<dyn Error>> {
   let client = Client::builder()
        .user_agent("Mozilla/5.0")
        .build()?;

    let html = client
        .get(url)
        .send()?
        .error_for_status()?
        .text()?;

    println!("{html}");

    Ok(())
}

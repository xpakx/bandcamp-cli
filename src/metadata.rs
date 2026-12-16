use reqwest::blocking::Client;
use std::error::Error;
use scraper::{Html, Selector};

pub fn extract_album(url: &str) -> Result<(), Box<dyn Error>> {
   let client = Client::builder()
        .user_agent("Mozilla/5.0")
        .build()?;

    let html = client
        .get(url)
        .send()?
        .error_for_status()?
        .text()?;

    extract_head_json_ld(&html);

    Ok(())
}


fn extract_head_json_ld(html: &str) {
    let document = Html::parse_document(html);

    let selector = Selector::parse(r#"head > script[type="application/ld+json"]"#)
        .expect("valid CSS selector");

    let Some(element) = document.select(&selector).next() else {
        return;
    };

    let raw_json: String = element.text().collect();
    let trimmed = raw_json.trim();

    println!("{trimmed}");

}

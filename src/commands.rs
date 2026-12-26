use url::Url;
use crate::MyContext;
use crate::search::{SearchResult, extract_collection, get_bandcamp_collection, search_bandcamp_api, search_bandcamp_tag};
use crate::metadata::{extract_album, get_album_data};
use crate::context::{CmdContext, FromContext};
use crate::config::MusicDir;

pub struct Name(pub String);
impl FromContext<MyContext> for Name {
    fn extract(ctx: &CmdContext<MyContext>) -> Self {
        Name(ctx.args.get(":name").cloned().unwrap_or_default())
    }
}

pub struct DashedName(pub String);
impl FromContext<MyContext> for DashedName {
    fn extract(ctx: &CmdContext<MyContext>) -> Self {
        let name = ctx.args.get(":name").cloned().unwrap_or_default();
        DashedName(name.replace(' ', "-"))
    }
}

pub fn search_album(Name(name): Name) {
    match search_bandcamp_api(&name) {
        Ok(data) => {
            println!("Response has {} results", data.auto.results.len());

            for item in data.auto.results {
                match item {
                    SearchResult::Band { id, name } => {
                        println!("Band ({id}): {name}");
                    }
                    SearchResult::Album { id, band_id, name, band_name, item_url_path } => {
                        println!("Album ({id}): {name} by {band_name} ({band_id})\n{item_url_path}");
                    }
                    SearchResult::Other => {}
               }
            }
        },
        Err(err) => eprintln!("Search failed for {name}: {err}"),
    }
}


pub fn is_valid_http_url(input: &str) -> bool {
    let Ok(url) = Url::parse(input.trim()) else {
        return false;
    };

    matches!(url.scheme(), "http" | "https") && url.has_host()
}


pub fn get_album(Name(name): Name, MusicDir(music_dir): MusicDir) {
    if is_valid_http_url(&name) {
        _ = extract_album(&name, &music_dir);
        return
    }

    match search_bandcamp_api(&name) {
        Ok(data) => {
            let first_album = data
                .auto
                .results
                .into_iter()
                .find(|item| matches!(item, SearchResult::Album { .. }));

            match first_album {
                Some(SearchResult::Album {id, band_id, name, band_name, item_url_path}) => {
                    println!("Album ({id}): {name} by {band_name} ({band_id})\n{item_url_path}");
                    _ = extract_album(&item_url_path, &music_dir);
                }
                _ => println!("No album found for {name}"),
            }
        }
        Err(err) => eprintln!("Search failed for {name}: {err}"),
    }
}


pub fn get_tracklist(Name(name): Name) {
    let album = match is_valid_http_url(&name) {
        true => get_album_data(&name),
        false => match search_bandcamp_api(&name) {
            Ok(data) => {
                let first_album = data
                    .auto
                    .results
                    .into_iter()
                    .find(|item| matches!(item, SearchResult::Album { .. }));

                match first_album {
                    Some(SearchResult::Album {item_url_path, ..}) => {
                        get_album_data(&item_url_path)
                    }
                    _ => Ok(None)
                }
            }
            Err(err) => Err(err)
        }
        
    };

    if let Ok(Some(album)) = album {
        for track in &album.trackinfo {
            let num = track.track_num;
            let name = &track.title;
            println!("{num:02}. {name}");
        }
    }

}


pub fn search_tag(DashedName(name): DashedName) {
    _ = search_bandcamp_tag(&name);
}

pub struct Id(pub u32);
impl FromContext<MyContext> for Id {
    fn extract(ctx: &CmdContext<MyContext>) -> Self {
        let id = ctx.args.get(":id")
            .and_then(|s| s.trim().parse::<u32>().ok())
            .unwrap_or_default();
        Id(id)
    }
}

pub fn get_collection(Id(id): Id) {
    _ = get_bandcamp_collection(id);
}


pub fn get_collection2(Name(name): Name) {
    _ = extract_collection(&name);
}

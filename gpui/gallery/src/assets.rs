//! The pictures of the items: the public files of the site.

use std::borrow::Cow;

use gpui::{AssetSource, Result, SharedString};

/// The fonts that GPUI asks for, by their names in Zed, before it writes letters in a drawing.
/// A browser lends none of its own, so the drawings get the faces of the site.
const DRAWN_FONTS: [(&str, &[u8]); 2] = [
    (
        "fonts/ibm-plex-sans/IBMPlexSans-Regular.ttf",
        include_bytes!("../fonts/Geist-Regular.ttf"),
    ),
    (
        "fonts/lilex/Lilex-Regular.ttf",
        include_bytes!("../fonts/Geist-SemiBold.ttf"),
    ),
];

pub struct SiteFiles;

impl AssetSource for SiteFiles {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let font = DRAWN_FONTS.iter().find(|(asked, _)| *asked == path);
        if let Some((_, bytes)) = font {
            return Ok(Some(Cow::Borrowed(*bytes)));
        }
        Ok(read(path.trim_start_matches('/')).map(Cow::Owned))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(Vec::new())
    }
}

#[cfg(not(target_family = "wasm"))]
fn read(path: &str) -> Option<Vec<u8>> {
    let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../..");
    let of_the_site = std::fs::read(format!("{root}/gallery/dioxus/public/{path}"));
    let of_the_items = || std::fs::read(format!("{root}/registry/files/public/{path}"));
    of_the_site.or_else(|_| of_the_items()).ok()
}

/// GPUI asks for the bytes at once, which a browser only gives as text to a blocking request.
#[cfg(target_family = "wasm")]
fn read(path: &str) -> Option<Vec<u8>> {
    let request = web_sys::XmlHttpRequest::new().ok()?;
    let is_async = false;
    request
        .open_with_async("GET", &format!("/{path}"), is_async)
        .ok()?;
    request
        .override_mime_type("text/plain; charset=x-user-defined")
        .ok()?;
    request.send().ok()?;
    let is_found = request.status() == Ok(200);
    if !is_found {
        return None;
    }
    let text = request.response_text().ok()??;
    // The low byte of each letter is the byte of the file.
    Some(text.chars().map(|letter| letter as u32 as u8).collect())
}

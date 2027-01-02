//! The real pictures of the site. An installed item keeps the drawing made from the name.

/// The kind of part, the name, and the address of its picture.
type Photo = (&'static str, &'static str, &'static str);

const PHOTOS: &[Photo] = include!(concat!(env!("OUT_DIR"), "/photos.rs"));

pub fn find_photo(part: &str, name: &str) -> Option<&'static str> {
    let mut photos = PHOTOS.iter();
    let (_, _, address) = photos.find(|(of, named, _)| *of == part && *named == name)?;
    Some(address)
}

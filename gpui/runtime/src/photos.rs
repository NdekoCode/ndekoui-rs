//! Real pictures in place of the drawn ones, as the rules of a page place them on the web.

use std::cell::Cell;

/// The address of the picture that stands for this name in this kind of part, such as
/// `("mesh-tile", "Mina Castell")`.
pub type FindPhoto = fn(part: &str, name: &str) -> Option<&'static str>;

thread_local! {
    static FIND: Cell<Option<FindPhoto>> = const { Cell::new(None) };
}

/// Call it once, when the app starts. Without it, each name keeps the drawing made from it.
pub fn show_photos(find: FindPhoto) {
    FIND.set(Some(find));
}

pub fn photo_of(part: &str, name: &str) -> Option<&'static str> {
    let find = FIND.get()?;
    find(part, name)
}

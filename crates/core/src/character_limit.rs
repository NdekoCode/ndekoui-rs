//! The rule of ndekoui's `useCharacterLimit`, without a DOM: a text field
//! takes a new text only while it fits the limit, its length counted as
//! JavaScript counts a string's length.

/// A string's length as JavaScript counts it, in UTF-16 code units: an
/// emoji outside the basic plane counts two.
pub fn js_length(text: &str) -> usize {
    text.encode_utf16().count()
}

/// Whether `text` fits a field that takes at most `max_length` characters.
pub fn fits_limit(text: &str, max_length: usize) -> bool {
    let length = js_length(text);
    length <= max_length
}

pub fn js_length(text: &str) -> usize {
    text.encode_utf16().count()
}

pub fn fits_limit(text: &str, max_length: usize) -> bool {
    let length = js_length(text);
    length <= max_length
}

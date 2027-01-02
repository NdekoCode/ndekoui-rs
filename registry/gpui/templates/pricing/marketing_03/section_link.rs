use ndekoui_gpui::page;

pub fn section_hash_of(href: &str) -> Option<&str> {
    let has_hash = href.starts_with('#');
    let has_name = href.len() > 1;
    let is_section_hash = has_hash && has_name;
    if !is_section_hash {
        return None;
    }
    Some(href)
}

pub fn scroll_to_section(hash: &str) {
    let Some(id) = hash.strip_prefix('#') else {
        return;
    };
    page::reveal_id(id);
}

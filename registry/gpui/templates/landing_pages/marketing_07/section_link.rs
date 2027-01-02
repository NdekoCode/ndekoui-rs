use ndekoui_gpui::page;

pub fn section_hash_of(href: &str) -> Option<&str> {
    let is_hash = href.starts_with('#');
    let names_a_section = href.len() > 1;
    let is_section_hash = is_hash && names_a_section;
    if !is_section_hash {
        return None;
    }
    Some(href)
}

pub fn scroll_to_section(hash: &str) {
    page::start_on(hash, 0.0, false);
}

pub fn follow_section(href: &str) {
    if let Some(hash) = section_hash_of(href) {
        scroll_to_section(hash);
    }
}

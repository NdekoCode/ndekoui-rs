use leptos::prelude::document;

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
    let Some(id) = hash.strip_prefix('#') else {
        return;
    };
    let Some(target) = document().get_element_by_id(id) else {
        return;
    };
    target.scroll_into_view();
}

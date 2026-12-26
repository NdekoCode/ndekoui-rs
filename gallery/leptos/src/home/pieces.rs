use crate::component_pages::{COMPONENT_PAGES, ComponentPage};

pub fn piece_of(name: &str) -> Option<&'static ComponentPage> {
    COMPONENT_PAGES.iter().find(|page| page.name == name)
}

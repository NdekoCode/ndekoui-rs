//! Finds the catalogue's components by name, for the pages that show a few
//! of them. A component the gallery does not have gives nothing.

use crate::component_pages::{COMPONENT_PAGES, ComponentPage};

pub fn piece_of(name: &str) -> Option<&'static ComponentPage> {
    COMPONENT_PAGES.iter().find(|page| page.name == name)
}

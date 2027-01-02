use super::frameworks::Framework;
use crate::registry::{gpui_item_named, has_gpui_page};

// NOTE: the page that GPUI draws itself, on this same site.
const GPUI_PAGE: &str = "/gpui/";

#[derive(Clone, PartialEq, Eq)]
pub enum Preview {
    Site,
    StandIn(String),
    GpuiPage(String),
}

impl Preview {
    pub fn note(&self) -> Option<String> {
        match self {
            Self::StandIn(note) => Some(note.clone()),
            Self::Site | Self::GpuiPage(_) => None,
        }
    }

    pub fn gpui_page(&self) -> Option<String> {
        match self {
            Self::GpuiPage(address) => Some(address.clone()),
            Self::Site | Self::StandIn(_) => None,
        }
    }
}

pub fn preview_of(chosen: Framework, drawn_with: Framework, item_name: &str) -> Preview {
    if chosen != Framework::Gpui {
        return Preview::Site;
    }
    if has_gpui_page(item_name) {
        return Preview::GpuiPage(format!("{GPUI_PAGE}?item={item_name}"));
    }
    let drawer = drawn_with.title();
    let is_in_gpui = gpui_item_named(item_name).is_some();
    if !is_in_gpui {
        return Preview::StandIn(format!("No GPUI version yet. Drawn by {drawer}."));
    }
    Preview::StandIn(format!("Drawn by {drawer}. The code is GPUI's."))
}

pub fn list_note_of(chosen: Framework, drawn_with: Framework) -> Option<String> {
    if chosen != Framework::Gpui {
        return None;
    }
    let drawer = drawn_with.title();
    Some(format!("Drawn by {drawer}. Code opens on GPUI."))
}

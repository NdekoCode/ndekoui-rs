use gpui::IntoElement;

use crate::components::blocks::search_01::Search01;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "search-01",
    frame: Frame::Page,
    draw: || Search01::new().into_any_element(),
}];

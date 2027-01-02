use gpui::IntoElement;

use crate::components::blocks::page_headers_01::PageHeaders01;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "page-headers-01",
    frame: Frame::Page,
    draw: || PageHeaders01::new().into_any_element(),
}];

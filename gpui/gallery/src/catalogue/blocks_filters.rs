use gpui::IntoElement;

use crate::components::blocks::filters_01::Filters01;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "filters-01",
    frame: Frame::Page,
    draw: || Filters01::new().into_any_element(),
}];

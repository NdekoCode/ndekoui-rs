use gpui::IntoElement;

use crate::components::blocks::docs_01::Docs01;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "docs-01",
    frame: Frame::Page,
    draw: || Docs01::new().into_any_element(),
}];

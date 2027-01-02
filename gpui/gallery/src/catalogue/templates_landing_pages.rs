use gpui::IntoElement;

use crate::components::templates::marketing_07::Marketing07;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "marketing-07",
    frame: Frame::Page,
    draw: || Marketing07::new().into_any_element(),
}];

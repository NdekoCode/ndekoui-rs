use gpui::IntoElement;

use crate::components::templates::marketing_06::Marketing06;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "marketing-06",
    frame: Frame::Page,
    draw: || Marketing06::new().into_any_element(),
}];

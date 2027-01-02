use gpui::IntoElement;

use crate::components::templates::marketing_03::Marketing03;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "marketing-03",
    frame: Frame::Page,
    draw: || Marketing03::new().into_any_element(),
}];

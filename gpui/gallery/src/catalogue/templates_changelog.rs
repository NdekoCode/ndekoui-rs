use gpui::IntoElement;

use crate::components::templates::marketing_04::Marketing04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "marketing-04",
    frame: Frame::Page,
    draw: || Marketing04::new().into_any_element(),
}];

use gpui::IntoElement;

use crate::components::templates::marketing_05::Marketing05;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "marketing-05",
    frame: Frame::Page,
    draw: || Marketing05::new().into_any_element(),
}];

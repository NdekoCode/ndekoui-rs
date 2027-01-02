use gpui::IntoElement;

use crate::components::templates::application_11::Application11;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "application-11",
    frame: Frame::Page,
    draw: || Application11::new().into_any_element(),
}];

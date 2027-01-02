use gpui::IntoElement;

use crate::components::templates::application_14::Application14;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "application-14",
    frame: Frame::Page,
    draw: || Application14::new().into_any_element(),
}];

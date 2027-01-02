use gpui::IntoElement;

use crate::components::templates::application_07::Application07;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "application-07",
    frame: Frame::Page,
    draw: || Application07::new().into_any_element(),
}];

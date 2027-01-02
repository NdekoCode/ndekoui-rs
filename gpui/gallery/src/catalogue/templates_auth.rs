use gpui::IntoElement;

use crate::components::templates::application_04::Application04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "application-04",
    frame: Frame::Page,
    draw: || Application04::new().into_any_element(),
}];

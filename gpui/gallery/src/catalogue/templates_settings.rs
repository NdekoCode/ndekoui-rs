use gpui::IntoElement;

use crate::components::templates::application_03::Application03;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "application-03",
    frame: Frame::Page,
    draw: || Application03::new().into_any_element(),
}];

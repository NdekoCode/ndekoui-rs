use gpui::IntoElement;

use crate::components::templates::application_01::Application01;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "application-01",
    frame: Frame::Page,
    draw: || Application01::new().into_any_element(),
}];

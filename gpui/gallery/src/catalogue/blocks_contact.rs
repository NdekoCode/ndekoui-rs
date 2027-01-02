use gpui::IntoElement;

use crate::components::blocks::contact_01::Contact01;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "contact-01",
    frame: Frame::Page,
    draw: || Contact01::new().into_any_element(),
}];

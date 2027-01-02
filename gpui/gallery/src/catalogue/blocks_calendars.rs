use gpui::IntoElement;

use crate::components::blocks::calendars_01::Calendars01;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "calendars-01",
    frame: Frame::Page,
    draw: || Calendars01::new().into_any_element(),
}];

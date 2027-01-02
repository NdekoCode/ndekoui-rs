use gpui::IntoElement;

use crate::components::blocks::automations_01::Automations01;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "automations-01",
    frame: Frame::Page,
    draw: || Automations01::new().into_any_element(),
}];

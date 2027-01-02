use gpui::IntoElement;

use crate::components::blocks::billing_01::Billing01;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[Page {
    name: "billing-01",
    frame: Frame::Page,
    draw: || Billing01::new().into_any_element(),
}];

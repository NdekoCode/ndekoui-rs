use gpui::IntoElement;

use crate::components::blocks::legal_01::Legal01;
use crate::components::blocks::legal_02::Legal02;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "legal-01",
        frame: Frame::Page,
        draw: || Legal01::new().into_any_element(),
    },
    Page {
        name: "legal-02",
        frame: Frame::Page,
        draw: || Legal02::new().into_any_element(),
    },
];

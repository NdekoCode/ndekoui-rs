use gpui::IntoElement;

use crate::components::blocks::headers_01::Headers01;
use crate::components::blocks::headers_02::Headers02;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "headers-01",
        frame: Frame::Page,
        draw: || Headers01::new().into_any_element(),
    },
    Page {
        name: "headers-02",
        frame: Frame::Page,
        draw: || Headers02::new().into_any_element(),
    },
];

use gpui::IntoElement;

use crate::components::blocks::stats_01::Stats01;
use crate::components::blocks::stats_02::Stats02;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "stats-01",
        frame: Frame::Page,
        draw: || Stats01::new().into_any_element(),
    },
    Page {
        name: "stats-02",
        frame: Frame::Page,
        draw: || Stats02::new().into_any_element(),
    },
];

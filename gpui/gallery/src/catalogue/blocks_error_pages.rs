use gpui::IntoElement;

use crate::components::blocks::error_pages_01::ErrorPages01;
use crate::components::blocks::error_pages_02::ErrorPages02;
use crate::components::blocks::error_pages_03::ErrorPages03;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "error-pages-01",
        frame: Frame::Page,
        draw: || ErrorPages01::new().into_any_element(),
    },
    Page {
        name: "error-pages-02",
        frame: Frame::Page,
        draw: || ErrorPages02::new().into_any_element(),
    },
    Page {
        name: "error-pages-03",
        frame: Frame::Page,
        draw: || ErrorPages03::new().into_any_element(),
    },
];

use gpui::IntoElement;

use crate::components::blocks::faqs_01::Faqs01;
use crate::components::blocks::faqs_02::Faqs02;
use crate::components::blocks::faqs_03::Faqs03;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "faqs-01",
        frame: Frame::Page,
        draw: || Faqs01::new().into_any_element(),
    },
    Page {
        name: "faqs-02",
        frame: Frame::Page,
        draw: || Faqs02::new().into_any_element(),
    },
    Page {
        name: "faqs-03",
        frame: Frame::Page,
        draw: || Faqs03::new().into_any_element(),
    },
];

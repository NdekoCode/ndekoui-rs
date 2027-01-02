use gpui::IntoElement;

use crate::components::templates::application_06::Application06;
use crate::components::templates::application_10::Application10;
use crate::components::templates::application_12::Application12;
use crate::components::templates::application_13::Application13;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "application-06",
        frame: Frame::Page,
        draw: || Application06::new().into_any_element(),
    },
    Page {
        name: "application-10",
        frame: Frame::Page,
        draw: || Application10::new().into_any_element(),
    },
    Page {
        name: "application-12",
        frame: Frame::Page,
        draw: || Application12::new().into_any_element(),
    },
    Page {
        name: "application-13",
        frame: Frame::Page,
        draw: || Application13::new().into_any_element(),
    },
];

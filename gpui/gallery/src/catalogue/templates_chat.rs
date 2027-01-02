use gpui::IntoElement;

use crate::components::templates::application_05::Application05;
use crate::components::templates::application_08::Application08;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "application-05",
        frame: Frame::Page,
        draw: || Application05::new().into_any_element(),
    },
    Page {
        name: "application-08",
        frame: Frame::Page,
        draw: || Application08::new().into_any_element(),
    },
];

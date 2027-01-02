use gpui::IntoElement;

use crate::components::templates::application_02::Application02;
use crate::components::templates::application_09::Application09;
use crate::components::templates::application_15::Application15;
use crate::components::templates::application_16::Application16;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "application-09",
        frame: Frame::Page,
        draw: || Application09::new().into_any_element(),
    },
    Page {
        name: "application-15",
        frame: Frame::Page,
        draw: || Application15::new().into_any_element(),
    },
    Page {
        name: "application-16",
        frame: Frame::Page,
        draw: || Application16::new().into_any_element(),
    },
    Page {
        name: "application-02",
        frame: Frame::Page,
        draw: || Application02::new().into_any_element(),
    },
];

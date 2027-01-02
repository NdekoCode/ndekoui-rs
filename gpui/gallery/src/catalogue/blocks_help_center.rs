use gpui::IntoElement;

use crate::components::blocks::help_center_01::HelpCenter01;
use crate::components::blocks::help_center_02::HelpCenter02;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "help-center-01",
        frame: Frame::Page,
        draw: || HelpCenter01::new().into_any_element(),
    },
    Page {
        name: "help-center-02",
        frame: Frame::Page,
        draw: || HelpCenter02::new().into_any_element(),
    },
];

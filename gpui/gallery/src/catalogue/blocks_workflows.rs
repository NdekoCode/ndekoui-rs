use gpui::IntoElement;

use crate::components::blocks::workflows_01::Workflows01;
use crate::components::blocks::workflows_02::Workflows02;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "workflows-01",
        frame: Frame::Page,
        draw: || Workflows01::new().into_any_element(),
    },
    Page {
        name: "workflows-02",
        frame: Frame::Page,
        draw: || Workflows02::new().into_any_element(),
    },
];

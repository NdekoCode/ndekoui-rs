use gpui::IntoElement;

use crate::components::blocks::ai_data_01::AiData01;
use crate::components::blocks::ai_data_02::AiData02;
use crate::components::blocks::ai_data_03::AiData03;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "ai-data-01",
        frame: Frame::Page,
        draw: || AiData01::new().into_any_element(),
    },
    Page {
        name: "ai-data-02",
        frame: Frame::Page,
        draw: || AiData02::new().into_any_element(),
    },
    Page {
        name: "ai-data-03",
        frame: Frame::Page,
        draw: || AiData03::new().into_any_element(),
    },
];

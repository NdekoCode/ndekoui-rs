use gpui::IntoElement;

use crate::components::blocks::ai_studio_block_01::AiStudioBlock01;
use crate::components::blocks::ai_studio_block_02::AiStudioBlock02;
use crate::components::blocks::ai_studio_block_03::AiStudioBlock03;
use crate::components::blocks::ai_studio_block_04::AiStudioBlock04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "ai-studio-block-01",
        frame: Frame::Page,
        draw: || AiStudioBlock01::new().into_any_element(),
    },
    Page {
        name: "ai-studio-block-02",
        frame: Frame::Page,
        draw: || AiStudioBlock02::new().into_any_element(),
    },
    Page {
        name: "ai-studio-block-03",
        frame: Frame::Page,
        draw: || AiStudioBlock03::new().into_any_element(),
    },
    Page {
        name: "ai-studio-block-04",
        frame: Frame::Page,
        draw: || AiStudioBlock04::new().into_any_element(),
    },
];

use gpui::IntoElement;

use crate::components::ai_studio::ai_studio_01::AiStudio01;
use crate::components::ai_studio::ai_studio_02::AiStudio02;
use crate::components::ai_studio::ai_studio_03::AiStudio03;
use crate::components::ai_studio::ai_studio_04::AiStudio04;
use crate::components::ai_studio::ai_studio_05::AiStudio05;
use crate::components::ai_studio::ai_studio_06::AiStudio06;
use crate::components::ai_studio::ai_studio_07::AiStudio07;
use crate::components::ai_studio::ai_studio_08::AiStudio08;
use crate::components::ai_studio::ai_studio_09::AiStudio09;
use crate::components::ai_studio::ai_studio_10::AiStudio10;
use crate::components::ai_studio::ai_studio_11::AiStudio11;
use crate::components::ai_studio::ai_studio_12::AiStudio12;
use crate::components::ai_studio::ai_studio_13::AiStudio13;
use crate::components::ai_studio::ai_studio_14::AiStudio14;
use crate::components::ai_studio::ai_studio_15::AiStudio15;
use crate::components::ai_studio::ai_studio_16::AiStudio16;
use crate::components::ai_studio::ai_studio_17::AiStudio17;
use crate::components::ai_studio::ai_studio_18::AiStudio18;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "ai-studio-01",
        frame: Frame::Wide,
        draw: || AiStudio01::new().into_any_element(),
    },
    Page {
        name: "ai-studio-02",
        frame: Frame::Wide,
        draw: || AiStudio02::new().into_any_element(),
    },
    Page {
        name: "ai-studio-03",
        frame: Frame::Wide,
        draw: || AiStudio03::new().into_any_element(),
    },
    Page {
        name: "ai-studio-04",
        frame: Frame::Wide,
        draw: || AiStudio04::new().into_any_element(),
    },
    Page {
        name: "ai-studio-05",
        frame: Frame::Wide,
        draw: || AiStudio05::new().into_any_element(),
    },
    Page {
        name: "ai-studio-06",
        frame: Frame::Wide,
        draw: || AiStudio06::new().into_any_element(),
    },
    Page {
        name: "ai-studio-07",
        frame: Frame::Wide,
        draw: || AiStudio07::new().into_any_element(),
    },
    Page {
        name: "ai-studio-08",
        frame: Frame::Wide,
        draw: || AiStudio08::new().into_any_element(),
    },
    Page {
        name: "ai-studio-09",
        frame: Frame::Wide,
        draw: || AiStudio09::new().into_any_element(),
    },
    Page {
        name: "ai-studio-10",
        frame: Frame::Wide,
        draw: || AiStudio10::new().into_any_element(),
    },
    Page {
        name: "ai-studio-11",
        frame: Frame::Wide,
        draw: || AiStudio11::new().into_any_element(),
    },
    Page {
        name: "ai-studio-12",
        frame: Frame::Wide,
        draw: || AiStudio12::new().into_any_element(),
    },
    Page {
        name: "ai-studio-13",
        frame: Frame::Wide,
        draw: || AiStudio13::new().into_any_element(),
    },
    Page {
        name: "ai-studio-14",
        frame: Frame::Wide,
        draw: || AiStudio14::new().into_any_element(),
    },
    Page {
        name: "ai-studio-15",
        frame: Frame::Wide,
        draw: || AiStudio15::new().into_any_element(),
    },
    Page {
        name: "ai-studio-16",
        frame: Frame::Wide,
        draw: || AiStudio16::new().into_any_element(),
    },
    Page {
        name: "ai-studio-17",
        frame: Frame::Wide,
        draw: || AiStudio17::new().into_any_element(),
    },
    Page {
        name: "ai-studio-18",
        frame: Frame::Wide,
        draw: || AiStudio18::new().into_any_element(),
    },
];

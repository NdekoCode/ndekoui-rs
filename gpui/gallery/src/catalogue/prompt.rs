use gpui::IntoElement;

use crate::components::prompt::prompt_01::Prompt01;
use crate::components::prompt::prompt_02::Prompt02;
use crate::components::prompt::prompt_03::Prompt03;
use crate::components::prompt::prompt_04::Prompt04;
use crate::components::prompt::prompt_05::Prompt05;
use crate::components::prompt::prompt_06::Prompt06;
use crate::components::prompt::prompt_07::Prompt07;
use crate::components::prompt::prompt_08::Prompt08;
use crate::components::prompt::prompt_09::Prompt09;
use crate::components::prompt::prompt_10::Prompt10;
use crate::components::prompt::prompt_11::Prompt11;
use crate::components::prompt::prompt_12::Prompt12;
use crate::components::prompt::prompt_13::Prompt13;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "prompt-01",
        frame: Frame::Wide,
        draw: || Prompt01::new().into_any_element(),
    },
    Page {
        name: "prompt-02",
        frame: Frame::Wide,
        draw: || Prompt02::new().into_any_element(),
    },
    Page {
        name: "prompt-03",
        frame: Frame::Wide,
        draw: || Prompt03::new().into_any_element(),
    },
    Page {
        name: "prompt-04",
        frame: Frame::Wide,
        draw: || Prompt04::new().into_any_element(),
    },
    Page {
        name: "prompt-05",
        frame: Frame::Wide,
        draw: || Prompt05::new().into_any_element(),
    },
    Page {
        name: "prompt-06",
        frame: Frame::Wide,
        draw: || Prompt06::new().into_any_element(),
    },
    Page {
        name: "prompt-07",
        frame: Frame::Full,
        draw: || Prompt07::new().into_any_element(),
    },
    Page {
        name: "prompt-08",
        frame: Frame::Full,
        draw: || Prompt08::new().into_any_element(),
    },
    Page {
        name: "prompt-09",
        frame: Frame::Wide,
        draw: || Prompt09::new().into_any_element(),
    },
    Page {
        name: "prompt-10",
        frame: Frame::Wide,
        draw: || Prompt10::new().into_any_element(),
    },
    Page {
        name: "prompt-11",
        frame: Frame::Wide,
        draw: || Prompt11::new().into_any_element(),
    },
    Page {
        name: "prompt-12",
        frame: Frame::Wide,
        draw: || Prompt12::new().into_any_element(),
    },
    Page {
        name: "prompt-13",
        frame: Frame::Wide,
        draw: || Prompt13::new().into_any_element(),
    },
];

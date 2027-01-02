use gpui::IntoElement;

use crate::components::assistant::assistant_01::Assistant01;
use crate::components::assistant::assistant_02::Assistant02;
use crate::components::assistant::assistant_03::Assistant03;
use crate::components::assistant::assistant_04::Assistant04;
use crate::components::assistant::assistant_05::Assistant05;
use crate::components::assistant::assistant_06::Assistant06;
use crate::components::assistant::assistant_07::Assistant07;
use crate::components::assistant::assistant_08::Assistant08;
use crate::components::assistant::assistant_09::Assistant09;
use crate::components::assistant::assistant_10::Assistant10;
use crate::components::assistant::assistant_11::Assistant11;
use crate::components::assistant::assistant_12::Assistant12;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "assistant-01",
        frame: Frame::Wide,
        draw: || Assistant01::new().into_any_element(),
    },
    Page {
        name: "assistant-02",
        frame: Frame::Compact,
        draw: || Assistant02::new().into_any_element(),
    },
    Page {
        name: "assistant-03",
        frame: Frame::Wide,
        draw: || Assistant03::new().into_any_element(),
    },
    Page {
        name: "assistant-04",
        frame: Frame::Wide,
        draw: || Assistant04::new().into_any_element(),
    },
    Page {
        name: "assistant-05",
        frame: Frame::Wide,
        draw: || Assistant05::new().into_any_element(),
    },
    Page {
        name: "assistant-06",
        frame: Frame::Wide,
        draw: || Assistant06::new().into_any_element(),
    },
    Page {
        name: "assistant-07",
        frame: Frame::Wide,
        draw: || Assistant07::new().into_any_element(),
    },
    Page {
        name: "assistant-08",
        frame: Frame::Wide,
        draw: || Assistant08::new().into_any_element(),
    },
    Page {
        name: "assistant-09",
        frame: Frame::Wide,
        draw: || Assistant09::new().into_any_element(),
    },
    Page {
        name: "assistant-10",
        frame: Frame::Wide,
        draw: || Assistant10::new().into_any_element(),
    },
    Page {
        name: "assistant-11",
        frame: Frame::Wide,
        draw: || Assistant11::new().into_any_element(),
    },
    Page {
        name: "assistant-12",
        frame: Frame::Compact,
        draw: || Assistant12::new().into_any_element(),
    },
];

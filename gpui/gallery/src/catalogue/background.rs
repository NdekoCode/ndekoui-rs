use gpui::IntoElement;

use crate::components::background::background_01::Background01;
use crate::components::background::background_02::Background02;
use crate::components::background::background_03::Background03;
use crate::components::background::background_04::Background04;
use crate::components::background::background_05::Background05;
use crate::components::background::background_06::Background06;
use crate::components::background::background_07::Background07;
use crate::components::background::background_08::Background08;
use crate::components::background::background_09::Background09;
use crate::components::background::background_10::Background10;
use crate::components::background::background_11::Background11;
use crate::components::background::background_12::Background12;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "background-01",
        frame: Frame::Full,
        draw: || Background01::new().into_any_element(),
    },
    Page {
        name: "background-02",
        frame: Frame::Full,
        draw: || Background02::new().into_any_element(),
    },
    Page {
        name: "background-03",
        frame: Frame::Full,
        draw: || Background03::new().into_any_element(),
    },
    Page {
        name: "background-04",
        frame: Frame::Full,
        draw: || Background04::new().into_any_element(),
    },
    Page {
        name: "background-05",
        frame: Frame::Full,
        draw: || Background05::new().into_any_element(),
    },
    Page {
        name: "background-06",
        frame: Frame::Full,
        draw: || Background06::new().into_any_element(),
    },
    Page {
        name: "background-07",
        frame: Frame::Full,
        draw: || Background07::new().into_any_element(),
    },
    Page {
        name: "background-08",
        frame: Frame::Full,
        draw: || Background08::new().into_any_element(),
    },
    Page {
        name: "background-09",
        frame: Frame::Full,
        draw: || Background09::new().into_any_element(),
    },
    Page {
        name: "background-10",
        frame: Frame::Full,
        draw: || Background10::new().into_any_element(),
    },
    Page {
        name: "background-11",
        frame: Frame::Full,
        draw: || Background11::new().into_any_element(),
    },
    Page {
        name: "background-12",
        frame: Frame::Full,
        draw: || Background12::new().into_any_element(),
    },
];

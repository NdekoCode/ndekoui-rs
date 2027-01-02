use gpui::IntoElement;

use crate::components::radio::radio_01::Radio01;
use crate::components::radio::radio_02::Radio02;
use crate::components::radio::radio_03::Radio03;
use crate::components::radio::radio_04::Radio04;
use crate::components::radio::radio_05::Radio05;
use crate::components::radio::radio_06::Radio06;
use crate::components::radio::radio_07::Radio07;
use crate::components::radio::radio_08::Radio08;
use crate::components::radio::radio_09::Radio09;
use crate::components::radio::radio_10::Radio10;
use crate::components::radio::radio_11::Radio11;
use crate::components::radio::radio_12::Radio12;
use crate::components::radio::radio_13::Radio13;
use crate::components::radio::radio_14::Radio14;
use crate::components::radio::radio_15::Radio15;
use crate::components::radio::radio_16::Radio16;
use crate::components::radio::radio_17::Radio17;
use crate::components::radio::radio_18::Radio18;
use crate::components::radio::radio_19::Radio19;
use crate::components::radio::radio_20::Radio20;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "radio-01",
        frame: Frame::Compact,
        draw: || Radio01::new().into_any_element(),
    },
    Page {
        name: "radio-02",
        frame: Frame::Compact,
        draw: || Radio02::new().into_any_element(),
    },
    Page {
        name: "radio-03",
        frame: Frame::Compact,
        draw: || Radio03::new().into_any_element(),
    },
    Page {
        name: "radio-04",
        frame: Frame::Compact,
        draw: || Radio04::new().into_any_element(),
    },
    Page {
        name: "radio-05",
        frame: Frame::Compact,
        draw: || Radio05::new().into_any_element(),
    },
    Page {
        name: "radio-06",
        frame: Frame::Compact,
        draw: || Radio06::new().into_any_element(),
    },
    Page {
        name: "radio-07",
        frame: Frame::Compact,
        draw: || Radio07::new().into_any_element(),
    },
    Page {
        name: "radio-08",
        frame: Frame::Compact,
        draw: || Radio08::new().into_any_element(),
    },
    Page {
        name: "radio-09",
        frame: Frame::Compact,
        draw: || Radio09::new().into_any_element(),
    },
    Page {
        name: "radio-10",
        frame: Frame::Compact,
        draw: || Radio10::new().into_any_element(),
    },
    Page {
        name: "radio-11",
        frame: Frame::Compact,
        draw: || Radio11::new().into_any_element(),
    },
    Page {
        name: "radio-12",
        frame: Frame::Compact,
        draw: || Radio12::new().into_any_element(),
    },
    Page {
        name: "radio-13",
        frame: Frame::Compact,
        draw: || Radio13::new().into_any_element(),
    },
    Page {
        name: "radio-14",
        frame: Frame::Compact,
        draw: || Radio14::new().into_any_element(),
    },
    Page {
        name: "radio-15",
        frame: Frame::Compact,
        draw: || Radio15::new().into_any_element(),
    },
    Page {
        name: "radio-16",
        frame: Frame::Compact,
        draw: || Radio16::new().into_any_element(),
    },
    Page {
        name: "radio-17",
        frame: Frame::Compact,
        draw: || Radio17::new().into_any_element(),
    },
    Page {
        name: "radio-18",
        frame: Frame::Compact,
        draw: || Radio18::new().into_any_element(),
    },
    Page {
        name: "radio-19",
        frame: Frame::Wide,
        draw: || Radio19::new().into_any_element(),
    },
    Page {
        name: "radio-20",
        frame: Frame::Compact,
        draw: || Radio20::new().into_any_element(),
    },
];

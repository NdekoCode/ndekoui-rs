use gpui::IntoElement;

use crate::components::accordion::accordion_01::Accordion01;
use crate::components::accordion::accordion_02::Accordion02;
use crate::components::accordion::accordion_03::Accordion03;
use crate::components::accordion::accordion_04::Accordion04;
use crate::components::accordion::accordion_05::Accordion05;
use crate::components::accordion::accordion_06::Accordion06;
use crate::components::accordion::accordion_07::Accordion07;
use crate::components::accordion::accordion_08::Accordion08;
use crate::components::accordion::accordion_09::Accordion09;
use crate::components::accordion::accordion_10::Accordion10;
use crate::components::accordion::accordion_11::Accordion11;
use crate::components::accordion::accordion_12::Accordion12;
use crate::components::accordion::accordion_13::Accordion13;
use crate::components::accordion::accordion_14::Accordion14;
use crate::components::accordion::accordion_15::Accordion15;
use crate::components::accordion::accordion_16::Accordion16;
use crate::components::accordion::accordion_17::Accordion17;
use crate::components::accordion::accordion_18::Accordion18;
use crate::components::accordion::accordion_19::Accordion19;
use crate::components::accordion::accordion_20::Accordion20;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "accordion-01",
        frame: Frame::Wide,
        draw: || Accordion01::new().into_any_element(),
    },
    Page {
        name: "accordion-02",
        frame: Frame::Wide,
        draw: || Accordion02::new().into_any_element(),
    },
    Page {
        name: "accordion-03",
        frame: Frame::Wide,
        draw: || Accordion03::new().into_any_element(),
    },
    Page {
        name: "accordion-04",
        frame: Frame::Wide,
        draw: || Accordion04::new().into_any_element(),
    },
    Page {
        name: "accordion-05",
        frame: Frame::Wide,
        draw: || Accordion05::new().into_any_element(),
    },
    Page {
        name: "accordion-06",
        frame: Frame::Wide,
        draw: || Accordion06::new().into_any_element(),
    },
    Page {
        name: "accordion-07",
        frame: Frame::Wide,
        draw: || Accordion07::new().into_any_element(),
    },
    Page {
        name: "accordion-08",
        frame: Frame::Wide,
        draw: || Accordion08::new().into_any_element(),
    },
    Page {
        name: "accordion-09",
        frame: Frame::Wide,
        draw: || Accordion09::new().into_any_element(),
    },
    Page {
        name: "accordion-10",
        frame: Frame::Wide,
        draw: || Accordion10::new().into_any_element(),
    },
    Page {
        name: "accordion-11",
        frame: Frame::Wide,
        draw: || Accordion11::new().into_any_element(),
    },
    Page {
        name: "accordion-12",
        frame: Frame::Wide,
        draw: || Accordion12::new().into_any_element(),
    },
    Page {
        name: "accordion-13",
        frame: Frame::Wide,
        draw: || Accordion13::new().into_any_element(),
    },
    Page {
        name: "accordion-14",
        frame: Frame::Wide,
        draw: || Accordion14::new().into_any_element(),
    },
    Page {
        name: "accordion-15",
        frame: Frame::Wide,
        draw: || Accordion15::new().into_any_element(),
    },
    Page {
        name: "accordion-16",
        frame: Frame::Wide,
        draw: || Accordion16::new().into_any_element(),
    },
    Page {
        name: "accordion-17",
        frame: Frame::Wide,
        draw: || Accordion17::new().into_any_element(),
    },
    Page {
        name: "accordion-18",
        frame: Frame::Wide,
        draw: || Accordion18::new().into_any_element(),
    },
    Page {
        name: "accordion-19",
        frame: Frame::Wide,
        draw: || Accordion19::new().into_any_element(),
    },
    Page {
        name: "accordion-20",
        frame: Frame::Wide,
        draw: || Accordion20::new().into_any_element(),
    },
];

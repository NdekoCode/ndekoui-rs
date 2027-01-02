use gpui::IntoElement;

use crate::components::stepper::stepper_01::Stepper01;
use crate::components::stepper::stepper_02::Stepper02;
use crate::components::stepper::stepper_03::Stepper03;
use crate::components::stepper::stepper_04::Stepper04;
use crate::components::stepper::stepper_05::Stepper05;
use crate::components::stepper::stepper_06::Stepper06;
use crate::components::stepper::stepper_07::Stepper07;
use crate::components::stepper::stepper_08::Stepper08;
use crate::components::stepper::stepper_09::Stepper09;
use crate::components::stepper::stepper_10::Stepper10;
use crate::components::stepper::stepper_11::Stepper11;
use crate::components::stepper::stepper_12::Stepper12;
use crate::components::stepper::stepper_13::Stepper13;
use crate::components::stepper::stepper_14::Stepper14;
use crate::components::stepper::stepper_15::Stepper15;
use crate::components::stepper::stepper_16::Stepper16;
use crate::components::stepper::stepper_17::Stepper17;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "stepper-01",
        frame: Frame::Full,
        draw: || Stepper01::new().into_any_element(),
    },
    Page {
        name: "stepper-02",
        frame: Frame::Full,
        draw: || Stepper02::new().into_any_element(),
    },
    Page {
        name: "stepper-03",
        frame: Frame::Full,
        draw: || Stepper03::new().into_any_element(),
    },
    Page {
        name: "stepper-04",
        frame: Frame::Full,
        draw: || Stepper04::new().into_any_element(),
    },
    Page {
        name: "stepper-05",
        frame: Frame::Full,
        draw: || Stepper05::new().into_any_element(),
    },
    Page {
        name: "stepper-06",
        frame: Frame::Full,
        draw: || Stepper06::new().into_any_element(),
    },
    Page {
        name: "stepper-07",
        frame: Frame::Full,
        draw: || Stepper07::new().into_any_element(),
    },
    Page {
        name: "stepper-08",
        frame: Frame::Full,
        draw: || Stepper08::new().into_any_element(),
    },
    Page {
        name: "stepper-09",
        frame: Frame::Full,
        draw: || Stepper09::new().into_any_element(),
    },
    Page {
        name: "stepper-10",
        frame: Frame::Full,
        draw: || Stepper10::new().into_any_element(),
    },
    Page {
        name: "stepper-11",
        frame: Frame::Full,
        draw: || Stepper11::new().into_any_element(),
    },
    Page {
        name: "stepper-12",
        frame: Frame::Full,
        draw: || Stepper12::new().into_any_element(),
    },
    Page {
        name: "stepper-13",
        frame: Frame::Full,
        draw: || Stepper13::new().into_any_element(),
    },
    Page {
        name: "stepper-14",
        frame: Frame::Wide,
        draw: || Stepper14::new().into_any_element(),
    },
    Page {
        name: "stepper-15",
        frame: Frame::Wide,
        draw: || Stepper15::new().into_any_element(),
    },
    Page {
        name: "stepper-16",
        frame: Frame::Wide,
        draw: || Stepper16::new().into_any_element(),
    },
    Page {
        name: "stepper-17",
        frame: Frame::Wide,
        draw: || Stepper17::new().into_any_element(),
    },
];

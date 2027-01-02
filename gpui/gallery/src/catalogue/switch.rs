use gpui::IntoElement;

use crate::components::switch::switch_01::Switch01;
use crate::components::switch::switch_02::Switch02;
use crate::components::switch::switch_03::Switch03;
use crate::components::switch::switch_04::Switch04;
use crate::components::switch::switch_05::Switch05;
use crate::components::switch::switch_06::Switch06;
use crate::components::switch::switch_07::Switch07;
use crate::components::switch::switch_08::Switch08;
use crate::components::switch::switch_09::Switch09;
use crate::components::switch::switch_10::Switch10;
use crate::components::switch::switch_11::Switch11;
use crate::components::switch::switch_12::Switch12;
use crate::components::switch::switch_13::Switch13;
use crate::components::switch::switch_14::Switch14;
use crate::components::switch::switch_15::Switch15;
use crate::components::switch::switch_16::Switch16;
use crate::components::switch::switch_17::Switch17;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "switch-01",
        frame: Frame::Compact,
        draw: || Switch01::new().into_any_element(),
    },
    Page {
        name: "switch-02",
        frame: Frame::Compact,
        draw: || Switch02::new().into_any_element(),
    },
    Page {
        name: "switch-03",
        frame: Frame::Compact,
        draw: || Switch03::new().into_any_element(),
    },
    Page {
        name: "switch-04",
        frame: Frame::Compact,
        draw: || Switch04::new().into_any_element(),
    },
    Page {
        name: "switch-05",
        frame: Frame::Compact,
        draw: || Switch05::new().into_any_element(),
    },
    Page {
        name: "switch-06",
        frame: Frame::Compact,
        draw: || Switch06::new().into_any_element(),
    },
    Page {
        name: "switch-07",
        frame: Frame::Compact,
        draw: || Switch07::new().into_any_element(),
    },
    Page {
        name: "switch-08",
        frame: Frame::Compact,
        draw: || Switch08::new().into_any_element(),
    },
    Page {
        name: "switch-09",
        frame: Frame::Compact,
        draw: || Switch09::new().into_any_element(),
    },
    Page {
        name: "switch-10",
        frame: Frame::Compact,
        draw: || Switch10::new().into_any_element(),
    },
    Page {
        name: "switch-11",
        frame: Frame::Compact,
        draw: || Switch11::new().into_any_element(),
    },
    Page {
        name: "switch-12",
        frame: Frame::Compact,
        draw: || Switch12::new().into_any_element(),
    },
    Page {
        name: "switch-13",
        frame: Frame::Compact,
        draw: || Switch13::new().into_any_element(),
    },
    Page {
        name: "switch-14",
        frame: Frame::Compact,
        draw: || Switch14::new().into_any_element(),
    },
    Page {
        name: "switch-15",
        frame: Frame::Compact,
        draw: || Switch15::new().into_any_element(),
    },
    Page {
        name: "switch-16",
        frame: Frame::Compact,
        draw: || Switch16::new().into_any_element(),
    },
    Page {
        name: "switch-17",
        frame: Frame::Compact,
        draw: || Switch17::new().into_any_element(),
    },
];

use gpui::IntoElement;

use crate::components::badge::badge_01::Badge01;
use crate::components::badge::badge_02::Badge02;
use crate::components::badge::badge_03::Badge03;
use crate::components::badge::badge_04::Badge04;
use crate::components::badge::badge_05::Badge05;
use crate::components::badge::badge_06::Badge06;
use crate::components::badge::badge_07::Badge07;
use crate::components::badge::badge_08::Badge08;
use crate::components::badge::badge_09::Badge09;
use crate::components::badge::badge_10::Badge10;
use crate::components::badge::badge_11::Badge11;
use crate::components::badge::badge_12::Badge12;
use crate::components::badge::badge_13::Badge13;
use crate::components::badge::badge_14::Badge14;
use crate::components::badge::badge_15::Badge15;
use crate::components::badge::badge_16::Badge16;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "badge-01",
        frame: Frame::Compact,
        draw: || Badge01::new().into_any_element(),
    },
    Page {
        name: "badge-02",
        frame: Frame::Compact,
        draw: || Badge02::new().into_any_element(),
    },
    Page {
        name: "badge-03",
        frame: Frame::Compact,
        draw: || Badge03::new().into_any_element(),
    },
    Page {
        name: "badge-04",
        frame: Frame::Compact,
        draw: || Badge04::new().into_any_element(),
    },
    Page {
        name: "badge-05",
        frame: Frame::Compact,
        draw: || Badge05::new().into_any_element(),
    },
    Page {
        name: "badge-06",
        frame: Frame::Compact,
        draw: || Badge06::new().into_any_element(),
    },
    Page {
        name: "badge-07",
        frame: Frame::Compact,
        draw: || Badge07::new().into_any_element(),
    },
    Page {
        name: "badge-08",
        frame: Frame::Compact,
        draw: || Badge08::new().into_any_element(),
    },
    Page {
        name: "badge-09",
        frame: Frame::Compact,
        draw: || Badge09::new().into_any_element(),
    },
    Page {
        name: "badge-10",
        frame: Frame::Compact,
        draw: || Badge10::new().into_any_element(),
    },
    Page {
        name: "badge-11",
        frame: Frame::Compact,
        draw: || Badge11::new().into_any_element(),
    },
    Page {
        name: "badge-12",
        frame: Frame::Compact,
        draw: || Badge12::new().into_any_element(),
    },
    Page {
        name: "badge-13",
        frame: Frame::Compact,
        draw: || Badge13::new().into_any_element(),
    },
    Page {
        name: "badge-14",
        frame: Frame::Compact,
        draw: || Badge14::new().into_any_element(),
    },
    Page {
        name: "badge-15",
        frame: Frame::Compact,
        draw: || Badge15::new().into_any_element(),
    },
    Page {
        name: "badge-16",
        frame: Frame::Compact,
        draw: || Badge16::new().into_any_element(),
    },
];

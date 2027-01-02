use gpui::IntoElement;

use crate::components::blocks::heroes_01::Heroes01;
use crate::components::blocks::heroes_02::Heroes02;
use crate::components::blocks::heroes_03::Heroes03;
use crate::components::blocks::heroes_04::Heroes04;
use crate::components::blocks::heroes_05::Heroes05;
use crate::components::blocks::heroes_06::Heroes06;
use crate::components::blocks::heroes_07::Heroes07;
use crate::components::blocks::heroes_08::Heroes08;
use crate::components::blocks::heroes_09::Heroes09;
use crate::components::blocks::heroes_10::Heroes10;
use crate::components::blocks::heroes_11::Heroes11;
use crate::components::blocks::heroes_12::Heroes12;
use crate::components::blocks::heroes_13::Heroes13;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "heroes-01",
        frame: Frame::Page,
        draw: || Heroes01::new().into_any_element(),
    },
    Page {
        name: "heroes-02",
        frame: Frame::Page,
        draw: || Heroes02::new().into_any_element(),
    },
    Page {
        name: "heroes-03",
        frame: Frame::Page,
        draw: || Heroes03::new().into_any_element(),
    },
    Page {
        name: "heroes-04",
        frame: Frame::Page,
        draw: || Heroes04::new().into_any_element(),
    },
    Page {
        name: "heroes-05",
        frame: Frame::Page,
        draw: || Heroes05::new().into_any_element(),
    },
    Page {
        name: "heroes-06",
        frame: Frame::Page,
        draw: || Heroes06::new().into_any_element(),
    },
    Page {
        name: "heroes-07",
        frame: Frame::Page,
        draw: || Heroes07::new().into_any_element(),
    },
    Page {
        name: "heroes-08",
        frame: Frame::Page,
        draw: || Heroes08::new().into_any_element(),
    },
    Page {
        name: "heroes-09",
        frame: Frame::Page,
        draw: || Heroes09::new().into_any_element(),
    },
    Page {
        name: "heroes-10",
        frame: Frame::Page,
        draw: || Heroes10::new().into_any_element(),
    },
    Page {
        name: "heroes-11",
        frame: Frame::Page,
        draw: || Heroes11::new().into_any_element(),
    },
    Page {
        name: "heroes-12",
        frame: Frame::Page,
        draw: || Heroes12::new().into_any_element(),
    },
    Page {
        name: "heroes-13",
        frame: Frame::Page,
        draw: || Heroes13::new().into_any_element(),
    },
];

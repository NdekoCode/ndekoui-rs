use gpui::IntoElement;

use crate::components::illustration::illustration_01::Illustration01;
use crate::components::illustration::illustration_02::Illustration02;
use crate::components::illustration::illustration_03::Illustration03;
use crate::components::illustration::illustration_04::Illustration04;
use crate::components::illustration::illustration_05::Illustration05;
use crate::components::illustration::illustration_06::Illustration06;
use crate::components::illustration::illustration_07::Illustration07;
use crate::components::illustration::illustration_08::Illustration08;
use crate::components::illustration::illustration_09::Illustration09;
use crate::components::illustration::illustration_10::Illustration10;
use crate::components::illustration::illustration_11::Illustration11;
use crate::components::illustration::illustration_12::Illustration12;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "illustration-01",
        frame: Frame::Wide,
        draw: || Illustration01::new().into_any_element(),
    },
    Page {
        name: "illustration-02",
        frame: Frame::Wide,
        draw: || Illustration02::new().into_any_element(),
    },
    Page {
        name: "illustration-03",
        frame: Frame::Wide,
        draw: || Illustration03::new().into_any_element(),
    },
    Page {
        name: "illustration-04",
        frame: Frame::Wide,
        draw: || Illustration04::new().into_any_element(),
    },
    Page {
        name: "illustration-05",
        frame: Frame::Wide,
        draw: || Illustration05::new().into_any_element(),
    },
    Page {
        name: "illustration-06",
        frame: Frame::Wide,
        draw: || Illustration06::new().into_any_element(),
    },
    Page {
        name: "illustration-07",
        frame: Frame::Wide,
        draw: || Illustration07::new().into_any_element(),
    },
    Page {
        name: "illustration-08",
        frame: Frame::Wide,
        draw: || Illustration08::new().into_any_element(),
    },
    Page {
        name: "illustration-09",
        frame: Frame::Wide,
        draw: || Illustration09::new().into_any_element(),
    },
    Page {
        name: "illustration-10",
        frame: Frame::Wide,
        draw: || Illustration10::new().into_any_element(),
    },
    Page {
        name: "illustration-11",
        frame: Frame::Wide,
        draw: || Illustration11::new().into_any_element(),
    },
    Page {
        name: "illustration-12",
        frame: Frame::Wide,
        draw: || Illustration12::new().into_any_element(),
    },
];

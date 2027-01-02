use gpui::IntoElement;

use crate::components::timeline::timeline_01::Timeline01;
use crate::components::timeline::timeline_02::Timeline02;
use crate::components::timeline::timeline_03::Timeline03;
use crate::components::timeline::timeline_04::Timeline04;
use crate::components::timeline::timeline_05::Timeline05;
use crate::components::timeline::timeline_06::Timeline06;
use crate::components::timeline::timeline_07::Timeline07;
use crate::components::timeline::timeline_08::Timeline08;
use crate::components::timeline::timeline_09::Timeline09;
use crate::components::timeline::timeline_10::Timeline10;
use crate::components::timeline::timeline_11::Timeline11;
use crate::components::timeline::timeline_12::Timeline12;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "timeline-01",
        frame: Frame::Wide,
        draw: || Timeline01::new().into_any_element(),
    },
    Page {
        name: "timeline-02",
        frame: Frame::Wide,
        draw: || Timeline02::new().into_any_element(),
    },
    Page {
        name: "timeline-03",
        frame: Frame::Wide,
        draw: || Timeline03::new().into_any_element(),
    },
    Page {
        name: "timeline-04",
        frame: Frame::Wide,
        draw: || Timeline04::new().into_any_element(),
    },
    Page {
        name: "timeline-05",
        frame: Frame::Wide,
        draw: || Timeline05::new().into_any_element(),
    },
    Page {
        name: "timeline-06",
        frame: Frame::Wide,
        draw: || Timeline06::new().into_any_element(),
    },
    Page {
        name: "timeline-07",
        frame: Frame::Wide,
        draw: || Timeline07::new().into_any_element(),
    },
    Page {
        name: "timeline-08",
        frame: Frame::Wide,
        draw: || Timeline08::new().into_any_element(),
    },
    Page {
        name: "timeline-09",
        frame: Frame::Wide,
        draw: || Timeline09::new().into_any_element(),
    },
    Page {
        name: "timeline-10",
        frame: Frame::Wide,
        draw: || Timeline10::new().into_any_element(),
    },
    Page {
        name: "timeline-11",
        frame: Frame::Full,
        draw: || Timeline11::new().into_any_element(),
    },
    Page {
        name: "timeline-12",
        frame: Frame::Full,
        draw: || Timeline12::new().into_any_element(),
    },
];

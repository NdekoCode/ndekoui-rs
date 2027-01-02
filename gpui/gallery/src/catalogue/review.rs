use gpui::IntoElement;

use crate::components::review::review_01::Review01;
use crate::components::review::review_02::Review02;
use crate::components::review::review_03::Review03;
use crate::components::review::review_04::Review04;
use crate::components::review::review_05::Review05;
use crate::components::review::review_06::Review06;
use crate::components::review::review_07::Review07;
use crate::components::review::review_08::Review08;
use crate::components::review::review_09::Review09;
use crate::components::review::review_10::Review10;
use crate::components::review::review_11::Review11;
use crate::components::review::review_12::Review12;
use crate::components::review::review_13::Review13;
use crate::components::review::review_14::Review14;
use crate::components::review::review_15::Review15;
use crate::components::review::review_16::Review16;
use crate::components::review::review_17::Review17;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "review-01",
        frame: Frame::Wide,
        draw: || Review01::new().into_any_element(),
    },
    Page {
        name: "review-02",
        frame: Frame::Wide,
        draw: || Review02::new().into_any_element(),
    },
    Page {
        name: "review-03",
        frame: Frame::Wide,
        draw: || Review03::new().into_any_element(),
    },
    Page {
        name: "review-04",
        frame: Frame::Full,
        draw: || Review04::new().into_any_element(),
    },
    Page {
        name: "review-05",
        frame: Frame::Full,
        draw: || Review05::new().into_any_element(),
    },
    Page {
        name: "review-06",
        frame: Frame::Wide,
        draw: || Review06::new().into_any_element(),
    },
    Page {
        name: "review-07",
        frame: Frame::Full,
        draw: || Review07::new().into_any_element(),
    },
    Page {
        name: "review-08",
        frame: Frame::Full,
        draw: || Review08::new().into_any_element(),
    },
    Page {
        name: "review-09",
        frame: Frame::Full,
        draw: || Review09::new().into_any_element(),
    },
    Page {
        name: "review-10",
        frame: Frame::Full,
        draw: || Review10::new().into_any_element(),
    },
    Page {
        name: "review-11",
        frame: Frame::Wide,
        draw: || Review11::new().into_any_element(),
    },
    Page {
        name: "review-12",
        frame: Frame::Wide,
        draw: || Review12::new().into_any_element(),
    },
    Page {
        name: "review-13",
        frame: Frame::Wide,
        draw: || Review13::new().into_any_element(),
    },
    Page {
        name: "review-14",
        frame: Frame::Wide,
        draw: || Review14::new().into_any_element(),
    },
    Page {
        name: "review-15",
        frame: Frame::Wide,
        draw: || Review15::new().into_any_element(),
    },
    Page {
        name: "review-16",
        frame: Frame::Wide,
        draw: || Review16::new().into_any_element(),
    },
    Page {
        name: "review-17",
        frame: Frame::Wide,
        draw: || Review17::new().into_any_element(),
    },
];

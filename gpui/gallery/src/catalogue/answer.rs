use gpui::IntoElement;

use crate::components::answer::answer_01::Answer01;
use crate::components::answer::answer_02::Answer02;
use crate::components::answer::answer_03::Answer03;
use crate::components::answer::answer_04::Answer04;
use crate::components::answer::answer_05::Answer05;
use crate::components::answer::answer_06::Answer06;
use crate::components::answer::answer_07::Answer07;
use crate::components::answer::answer_08::Answer08;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "answer-01",
        frame: Frame::Wide,
        draw: || Answer01::new().into_any_element(),
    },
    Page {
        name: "answer-02",
        frame: Frame::Wide,
        draw: || Answer02::new().into_any_element(),
    },
    Page {
        name: "answer-03",
        frame: Frame::Wide,
        draw: || Answer03::new().into_any_element(),
    },
    Page {
        name: "answer-04",
        frame: Frame::Wide,
        draw: || Answer04::new().into_any_element(),
    },
    Page {
        name: "answer-05",
        frame: Frame::Full,
        draw: || Answer05::new().into_any_element(),
    },
    Page {
        name: "answer-06",
        frame: Frame::Full,
        draw: || Answer06::new().into_any_element(),
    },
    Page {
        name: "answer-07",
        frame: Frame::Wide,
        draw: || Answer07::new().into_any_element(),
    },
    Page {
        name: "answer-08",
        frame: Frame::Wide,
        draw: || Answer08::new().into_any_element(),
    },
];

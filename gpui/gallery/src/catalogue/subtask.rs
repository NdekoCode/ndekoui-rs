use gpui::IntoElement;

use crate::components::subtask::subtask_01::Subtask01;
use crate::components::subtask::subtask_02::Subtask02;
use crate::components::subtask::subtask_03::Subtask03;
use crate::components::subtask::subtask_04::Subtask04;
use crate::components::subtask::subtask_05::Subtask05;
use crate::components::subtask::subtask_06::Subtask06;
use crate::components::subtask::subtask_07::Subtask07;
use crate::components::subtask::subtask_08::Subtask08;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "subtask-01",
        frame: Frame::Wide,
        draw: || Subtask01::new().into_any_element(),
    },
    Page {
        name: "subtask-02",
        frame: Frame::Wide,
        draw: || Subtask02::new().into_any_element(),
    },
    Page {
        name: "subtask-03",
        frame: Frame::Wide,
        draw: || Subtask03::new().into_any_element(),
    },
    Page {
        name: "subtask-04",
        frame: Frame::Wide,
        draw: || Subtask04::new().into_any_element(),
    },
    Page {
        name: "subtask-05",
        frame: Frame::Wide,
        draw: || Subtask05::new().into_any_element(),
    },
    Page {
        name: "subtask-06",
        frame: Frame::Wide,
        draw: || Subtask06::new().into_any_element(),
    },
    Page {
        name: "subtask-07",
        frame: Frame::Wide,
        draw: || Subtask07::new().into_any_element(),
    },
    Page {
        name: "subtask-08",
        frame: Frame::Wide,
        draw: || Subtask08::new().into_any_element(),
    },
];

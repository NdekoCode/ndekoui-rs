use gpui::IntoElement;

use crate::components::notes::notes_01::Notes01;
use crate::components::notes::notes_02::Notes02;
use crate::components::notes::notes_03::Notes03;
use crate::components::notes::notes_04::Notes04;
use crate::components::notes::notes_05::Notes05;
use crate::components::notes::notes_06::Notes06;
use crate::components::notes::notes_07::Notes07;
use crate::components::notes::notes_08::Notes08;
use crate::components::notes::notes_09::Notes09;
use crate::components::notes::notes_10::Notes10;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "notes-01",
        frame: Frame::Full,
        draw: || Notes01::new().into_any_element(),
    },
    Page {
        name: "notes-02",
        frame: Frame::Full,
        draw: || Notes02::new().into_any_element(),
    },
    Page {
        name: "notes-03",
        frame: Frame::Wide,
        draw: || Notes03::new().into_any_element(),
    },
    Page {
        name: "notes-04",
        frame: Frame::Compact,
        draw: || Notes04::new().into_any_element(),
    },
    Page {
        name: "notes-05",
        frame: Frame::Full,
        draw: || Notes05::new().into_any_element(),
    },
    Page {
        name: "notes-06",
        frame: Frame::Compact,
        draw: || Notes06::new().into_any_element(),
    },
    Page {
        name: "notes-07",
        frame: Frame::Full,
        draw: || Notes07::new().into_any_element(),
    },
    Page {
        name: "notes-08",
        frame: Frame::Full,
        draw: || Notes08::new().into_any_element(),
    },
    Page {
        name: "notes-09",
        frame: Frame::Wide,
        draw: || Notes09::new().into_any_element(),
    },
    Page {
        name: "notes-10",
        frame: Frame::Compact,
        draw: || Notes10::new().into_any_element(),
    },
];

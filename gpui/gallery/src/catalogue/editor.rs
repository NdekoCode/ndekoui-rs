use gpui::IntoElement;

use crate::components::editor::editor_01::Editor01;
use crate::components::editor::editor_02::Editor02;
use crate::components::editor::editor_03::Editor03;
use crate::components::editor::editor_04::Editor04;
use crate::components::editor::editor_05::Editor05;
use crate::components::editor::editor_06::Editor06;
use crate::components::editor::editor_07::Editor07;
use crate::components::editor::editor_08::Editor08;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "editor-01",
        frame: Frame::Wide,
        draw: || Editor01::new().into_any_element(),
    },
    Page {
        name: "editor-02",
        frame: Frame::Wide,
        draw: || Editor02::new().into_any_element(),
    },
    Page {
        name: "editor-03",
        frame: Frame::Full,
        draw: || Editor03::new().into_any_element(),
    },
    Page {
        name: "editor-04",
        frame: Frame::Full,
        draw: || Editor04::new().into_any_element(),
    },
    Page {
        name: "editor-05",
        frame: Frame::Full,
        draw: || Editor05::new().into_any_element(),
    },
    Page {
        name: "editor-06",
        frame: Frame::Wide,
        draw: || Editor06::new().into_any_element(),
    },
    Page {
        name: "editor-07",
        frame: Frame::Wide,
        draw: || Editor07::new().into_any_element(),
    },
    Page {
        name: "editor-08",
        frame: Frame::Full,
        draw: || Editor08::new().into_any_element(),
    },
];

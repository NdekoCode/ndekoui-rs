use gpui::IntoElement;

use crate::components::blocks::boards_01::Boards01;
use crate::components::blocks::boards_02::Boards02;
use crate::components::blocks::boards_03::Boards03;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "boards-01",
        frame: Frame::Page,
        draw: || Boards01::new().into_any_element(),
    },
    Page {
        name: "boards-02",
        frame: Frame::Page,
        draw: || Boards02::new().into_any_element(),
    },
    Page {
        name: "boards-03",
        frame: Frame::Page,
        draw: || Boards03::new().into_any_element(),
    },
];

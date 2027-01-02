use gpui::IntoElement;

use crate::components::kanban::kanban_01::Kanban01;
use crate::components::kanban::kanban_02::Kanban02;
use crate::components::kanban::kanban_03::Kanban03;
use crate::components::kanban::kanban_04::Kanban04;
use crate::components::kanban::kanban_05::Kanban05;
use crate::components::kanban::kanban_06::Kanban06;
use crate::components::kanban::kanban_07::Kanban07;
use crate::components::kanban::kanban_08::Kanban08;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "kanban-01",
        frame: Frame::Full,
        draw: || Kanban01::new().into_any_element(),
    },
    Page {
        name: "kanban-02",
        frame: Frame::Full,
        draw: || Kanban02::new().into_any_element(),
    },
    Page {
        name: "kanban-03",
        frame: Frame::Full,
        draw: || Kanban03::new().into_any_element(),
    },
    Page {
        name: "kanban-04",
        frame: Frame::Full,
        draw: || Kanban04::new().into_any_element(),
    },
    Page {
        name: "kanban-05",
        frame: Frame::Full,
        draw: || Kanban05::new().into_any_element(),
    },
    Page {
        name: "kanban-06",
        frame: Frame::Full,
        draw: || Kanban06::new().into_any_element(),
    },
    Page {
        name: "kanban-07",
        frame: Frame::Full,
        draw: || Kanban07::new().into_any_element(),
    },
    Page {
        name: "kanban-08",
        frame: Frame::Full,
        draw: || Kanban08::new().into_any_element(),
    },
];

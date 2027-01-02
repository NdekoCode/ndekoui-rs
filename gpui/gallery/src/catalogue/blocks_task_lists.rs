use gpui::IntoElement;

use crate::components::blocks::task_lists_01::TaskLists01;
use crate::components::blocks::task_lists_02::TaskLists02;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "task-lists-01",
        frame: Frame::Page,
        draw: || TaskLists01::new().into_any_element(),
    },
    Page {
        name: "task-lists-02",
        frame: Frame::Page,
        draw: || TaskLists02::new().into_any_element(),
    },
];

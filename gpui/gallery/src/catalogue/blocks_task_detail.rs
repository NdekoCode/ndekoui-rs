use gpui::IntoElement;

use crate::components::blocks::task_detail_01::TaskDetail01;
use crate::components::blocks::task_detail_02::TaskDetail02;
use crate::components::blocks::task_detail_03::TaskDetail03;
use crate::components::blocks::task_detail_04::TaskDetail04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "task-detail-01",
        frame: Frame::Page,
        draw: || TaskDetail01::new().into_any_element(),
    },
    Page {
        name: "task-detail-02",
        frame: Frame::Page,
        draw: || TaskDetail02::new().into_any_element(),
    },
    Page {
        name: "task-detail-03",
        frame: Frame::Page,
        draw: || TaskDetail03::new().into_any_element(),
    },
    Page {
        name: "task-detail-04",
        frame: Frame::Page,
        draw: || TaskDetail04::new().into_any_element(),
    },
];

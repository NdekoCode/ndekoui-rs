use gpui::IntoElement;

use crate::components::gantt::gantt_01::Gantt01;
use crate::components::gantt::gantt_02::Gantt02;
use crate::components::gantt::gantt_03::Gantt03;
use crate::components::gantt::gantt_04::Gantt04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "gantt-01",
        frame: Frame::Full,
        draw: || Gantt01::new().into_any_element(),
    },
    Page {
        name: "gantt-02",
        frame: Frame::Full,
        draw: || Gantt02::new().into_any_element(),
    },
    Page {
        name: "gantt-03",
        frame: Frame::Full,
        draw: || Gantt03::new().into_any_element(),
    },
    Page {
        name: "gantt-04",
        frame: Frame::Full,
        draw: || Gantt04::new().into_any_element(),
    },
];

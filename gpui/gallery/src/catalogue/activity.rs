use gpui::IntoElement;

use crate::components::activity::activity_01::Activity01;
use crate::components::activity::activity_02::Activity02;
use crate::components::activity::activity_03::Activity03;
use crate::components::activity::activity_04::Activity04;
use crate::components::activity::activity_05::Activity05;
use crate::components::activity::activity_06::Activity06;
use crate::components::activity::activity_07::Activity07;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "activity-01",
        frame: Frame::Wide,
        draw: || Activity01::new().into_any_element(),
    },
    Page {
        name: "activity-02",
        frame: Frame::Wide,
        draw: || Activity02::new().into_any_element(),
    },
    Page {
        name: "activity-03",
        frame: Frame::Compact,
        draw: || Activity03::new().into_any_element(),
    },
    Page {
        name: "activity-04",
        frame: Frame::Wide,
        draw: || Activity04::new().into_any_element(),
    },
    Page {
        name: "activity-05",
        frame: Frame::Wide,
        draw: || Activity05::new().into_any_element(),
    },
    Page {
        name: "activity-06",
        frame: Frame::Wide,
        draw: || Activity06::new().into_any_element(),
    },
    Page {
        name: "activity-07",
        frame: Frame::Wide,
        draw: || Activity07::new().into_any_element(),
    },
];

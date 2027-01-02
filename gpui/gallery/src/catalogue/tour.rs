use gpui::IntoElement;

use crate::components::tour::tour_01::Tour01;
use crate::components::tour::tour_02::Tour02;
use crate::components::tour::tour_03::Tour03;
use crate::components::tour::tour_04::Tour04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "tour-01",
        frame: Frame::Wide,
        draw: || Tour01::new().into_any_element(),
    },
    Page {
        name: "tour-02",
        frame: Frame::Compact,
        draw: || Tour02::new().into_any_element(),
    },
    Page {
        name: "tour-03",
        frame: Frame::Compact,
        draw: || Tour03::new().into_any_element(),
    },
    Page {
        name: "tour-04",
        frame: Frame::Compact,
        draw: || Tour04::new().into_any_element(),
    },
];

use gpui::IntoElement;

use crate::components::rating::rating_01::Rating01;
use crate::components::rating::rating_02::Rating02;
use crate::components::rating::rating_03::Rating03;
use crate::components::rating::rating_04::Rating04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "rating-01",
        frame: Frame::Compact,
        draw: || Rating01::new().into_any_element(),
    },
    Page {
        name: "rating-02",
        frame: Frame::Compact,
        draw: || Rating02::new().into_any_element(),
    },
    Page {
        name: "rating-03",
        frame: Frame::Wide,
        draw: || Rating03::new().into_any_element(),
    },
    Page {
        name: "rating-04",
        frame: Frame::Wide,
        draw: || Rating04::new().into_any_element(),
    },
];

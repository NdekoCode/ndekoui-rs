use gpui::IntoElement;

use crate::components::sortable::sortable_01::Sortable01;
use crate::components::sortable::sortable_02::Sortable02;
use crate::components::sortable::sortable_03::Sortable03;
use crate::components::sortable::sortable_04::Sortable04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "sortable-01",
        frame: Frame::Compact,
        draw: || Sortable01::new().into_any_element(),
    },
    Page {
        name: "sortable-02",
        frame: Frame::Wide,
        draw: || Sortable02::new().into_any_element(),
    },
    Page {
        name: "sortable-03",
        frame: Frame::Compact,
        draw: || Sortable03::new().into_any_element(),
    },
    Page {
        name: "sortable-04",
        frame: Frame::Wide,
        draw: || Sortable04::new().into_any_element(),
    },
];

use gpui::IntoElement;

use crate::components::blocks::maps_01::Maps01;
use crate::components::blocks::maps_02::Maps02;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "maps-01",
        frame: Frame::Page,
        draw: || Maps01::new().into_any_element(),
    },
    Page {
        name: "maps-02",
        frame: Frame::Page,
        draw: || Maps02::new().into_any_element(),
    },
];

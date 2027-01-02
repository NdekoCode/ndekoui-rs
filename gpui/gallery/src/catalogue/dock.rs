use gpui::IntoElement;

use crate::components::dock::dock_01::Dock01;
use crate::components::dock::dock_02::Dock02;
use crate::components::dock::dock_03::Dock03;
use crate::components::dock::dock_04::Dock04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "dock-01",
        frame: Frame::Wide,
        draw: || Dock01::new().into_any_element(),
    },
    Page {
        name: "dock-02",
        frame: Frame::Wide,
        draw: || Dock02::new().into_any_element(),
    },
    Page {
        name: "dock-03",
        frame: Frame::Compact,
        draw: || Dock03::new().into_any_element(),
    },
    Page {
        name: "dock-04",
        frame: Frame::Compact,
        draw: || Dock04::new().into_any_element(),
    },
];

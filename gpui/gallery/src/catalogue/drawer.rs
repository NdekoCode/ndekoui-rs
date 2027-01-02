use gpui::IntoElement;

use crate::components::drawer::drawer_01::Drawer01;
use crate::components::drawer::drawer_02::Drawer02;
use crate::components::drawer::drawer_03::Drawer03;
use crate::components::drawer::drawer_04::Drawer04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "drawer-01",
        frame: Frame::Compact,
        draw: || Drawer01::new().into_any_element(),
    },
    Page {
        name: "drawer-02",
        frame: Frame::Compact,
        draw: || Drawer02::new().into_any_element(),
    },
    Page {
        name: "drawer-03",
        frame: Frame::Compact,
        draw: || Drawer03::new().into_any_element(),
    },
    Page {
        name: "drawer-04",
        frame: Frame::Compact,
        draw: || Drawer04::new().into_any_element(),
    },
];

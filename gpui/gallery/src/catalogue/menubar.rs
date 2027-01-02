use gpui::IntoElement;

use crate::components::menubar::menubar_01::Menubar01;
use crate::components::menubar::menubar_02::Menubar02;
use crate::components::menubar::menubar_03::Menubar03;
use crate::components::menubar::menubar_04::Menubar04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "menubar-01",
        frame: Frame::Wide,
        draw: || Menubar01::new().into_any_element(),
    },
    Page {
        name: "menubar-02",
        frame: Frame::Wide,
        draw: || Menubar02::new().into_any_element(),
    },
    Page {
        name: "menubar-03",
        frame: Frame::Wide,
        draw: || Menubar03::new().into_any_element(),
    },
    Page {
        name: "menubar-04",
        frame: Frame::Compact,
        draw: || Menubar04::new().into_any_element(),
    },
];

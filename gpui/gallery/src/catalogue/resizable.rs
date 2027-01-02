use gpui::IntoElement;

use crate::components::resizable::resizable_01::Resizable01;
use crate::components::resizable::resizable_02::Resizable02;
use crate::components::resizable::resizable_03::Resizable03;
use crate::components::resizable::resizable_04::Resizable04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "resizable-01",
        frame: Frame::Wide,
        draw: || Resizable01::new().into_any_element(),
    },
    Page {
        name: "resizable-02",
        frame: Frame::Wide,
        draw: || Resizable02::new().into_any_element(),
    },
    Page {
        name: "resizable-03",
        frame: Frame::Wide,
        draw: || Resizable03::new().into_any_element(),
    },
    Page {
        name: "resizable-04",
        frame: Frame::Wide,
        draw: || Resizable04::new().into_any_element(),
    },
];

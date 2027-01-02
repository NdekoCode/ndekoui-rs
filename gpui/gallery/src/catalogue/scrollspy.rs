use gpui::IntoElement;

use crate::components::scrollspy::scrollspy_01::Scrollspy01;
use crate::components::scrollspy::scrollspy_02::Scrollspy02;
use crate::components::scrollspy::scrollspy_03::Scrollspy03;
use crate::components::scrollspy::scrollspy_04::Scrollspy04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "scrollspy-01",
        frame: Frame::Wide,
        draw: || Scrollspy01::new().into_any_element(),
    },
    Page {
        name: "scrollspy-02",
        frame: Frame::Wide,
        draw: || Scrollspy02::new().into_any_element(),
    },
    Page {
        name: "scrollspy-03",
        frame: Frame::Wide,
        draw: || Scrollspy03::new().into_any_element(),
    },
    Page {
        name: "scrollspy-04",
        frame: Frame::Full,
        draw: || Scrollspy04::new().into_any_element(),
    },
];

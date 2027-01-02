use gpui::IntoElement;

use crate::components::blocks::footers_01::Footers01;
use crate::components::blocks::footers_02::Footers02;
use crate::components::blocks::footers_03::Footers03;
use crate::components::blocks::footers_04::Footers04;
use crate::components::blocks::footers_05::Footers05;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "footers-01",
        frame: Frame::Page,
        draw: || Footers01::new().into_any_element(),
    },
    Page {
        name: "footers-02",
        frame: Frame::Page,
        draw: || Footers02::new().into_any_element(),
    },
    Page {
        name: "footers-03",
        frame: Frame::Page,
        draw: || Footers03::new().into_any_element(),
    },
    Page {
        name: "footers-04",
        frame: Frame::Page,
        draw: || Footers04::new().into_any_element(),
    },
    Page {
        name: "footers-05",
        frame: Frame::Page,
        draw: || Footers05::new().into_any_element(),
    },
];

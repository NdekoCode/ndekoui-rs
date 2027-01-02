use gpui::IntoElement;

use crate::components::blocks::ctas_01::Ctas01;
use crate::components::blocks::ctas_02::Ctas02;
use crate::components::blocks::ctas_03::Ctas03;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "ctas-01",
        frame: Frame::Page,
        draw: || Ctas01::new().into_any_element(),
    },
    Page {
        name: "ctas-02",
        frame: Frame::Page,
        draw: || Ctas02::new().into_any_element(),
    },
    Page {
        name: "ctas-03",
        frame: Frame::Page,
        draw: || Ctas03::new().into_any_element(),
    },
];

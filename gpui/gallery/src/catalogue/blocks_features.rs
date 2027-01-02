use gpui::IntoElement;

use crate::components::blocks::features_01::Features01;
use crate::components::blocks::features_02::Features02;
use crate::components::blocks::features_03::Features03;
use crate::components::blocks::features_04::Features04;
use crate::components::blocks::features_05::Features05;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "features-01",
        frame: Frame::Page,
        draw: || Features01::new().into_any_element(),
    },
    Page {
        name: "features-02",
        frame: Frame::Page,
        draw: || Features02::new().into_any_element(),
    },
    Page {
        name: "features-03",
        frame: Frame::Page,
        draw: || Features03::new().into_any_element(),
    },
    Page {
        name: "features-04",
        frame: Frame::Page,
        draw: || Features04::new().into_any_element(),
    },
    Page {
        name: "features-05",
        frame: Frame::Page,
        draw: || Features05::new().into_any_element(),
    },
];

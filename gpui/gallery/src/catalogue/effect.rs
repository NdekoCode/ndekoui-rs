use gpui::IntoElement;

use crate::components::effect::effect_01::Effect01;
use crate::components::effect::effect_02::Effect02;
use crate::components::effect::effect_03::Effect03;
use crate::components::effect::effect_04::Effect04;
use crate::components::effect::effect_05::Effect05;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "effect-01",
        frame: Frame::Compact,
        draw: || Effect01::new().into_any_element(),
    },
    Page {
        name: "effect-02",
        frame: Frame::Compact,
        draw: || Effect02::new().into_any_element(),
    },
    Page {
        name: "effect-03",
        frame: Frame::Compact,
        draw: || Effect03::new().into_any_element(),
    },
    Page {
        name: "effect-04",
        frame: Frame::Compact,
        draw: || Effect04::new().into_any_element(),
    },
    Page {
        name: "effect-05",
        frame: Frame::Compact,
        draw: || Effect05::new().into_any_element(),
    },
];

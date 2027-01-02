use gpui::IntoElement;

use crate::components::text_effect::text_effect_01::TextEffect01;
use crate::components::text_effect::text_effect_02::TextEffect02;
use crate::components::text_effect::text_effect_03::TextEffect03;
use crate::components::text_effect::text_effect_04::TextEffect04;
use crate::components::text_effect::text_effect_05::TextEffect05;
use crate::components::text_effect::text_effect_06::TextEffect06;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "text-effect-01",
        frame: Frame::Wide,
        draw: || TextEffect01::new().into_any_element(),
    },
    Page {
        name: "text-effect-02",
        frame: Frame::Wide,
        draw: || TextEffect02::new().into_any_element(),
    },
    Page {
        name: "text-effect-03",
        frame: Frame::Wide,
        draw: || TextEffect03::new().into_any_element(),
    },
    Page {
        name: "text-effect-04",
        frame: Frame::Wide,
        draw: || TextEffect04::new().into_any_element(),
    },
    Page {
        name: "text-effect-05",
        frame: Frame::Wide,
        draw: || TextEffect05::new().into_any_element(),
    },
    Page {
        name: "text-effect-06",
        frame: Frame::Wide,
        draw: || TextEffect06::new().into_any_element(),
    },
];

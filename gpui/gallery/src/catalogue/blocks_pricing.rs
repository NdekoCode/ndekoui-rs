use gpui::IntoElement;

use crate::components::blocks::pricing_01::Pricing01;
use crate::components::blocks::pricing_02::Pricing02;
use crate::components::blocks::pricing_03::Pricing03;
use crate::components::blocks::pricing_04::Pricing04;
use crate::components::blocks::pricing_05::Pricing05;
use crate::components::blocks::pricing_06::Pricing06;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "pricing-01",
        frame: Frame::Page,
        draw: || Pricing01::new().into_any_element(),
    },
    Page {
        name: "pricing-02",
        frame: Frame::Page,
        draw: || Pricing02::new().into_any_element(),
    },
    Page {
        name: "pricing-03",
        frame: Frame::Page,
        draw: || Pricing03::new().into_any_element(),
    },
    Page {
        name: "pricing-04",
        frame: Frame::Page,
        draw: || Pricing04::new().into_any_element(),
    },
    Page {
        name: "pricing-05",
        frame: Frame::Page,
        draw: || Pricing05::new().into_any_element(),
    },
    Page {
        name: "pricing-06",
        frame: Frame::Page,
        draw: || Pricing06::new().into_any_element(),
    },
];

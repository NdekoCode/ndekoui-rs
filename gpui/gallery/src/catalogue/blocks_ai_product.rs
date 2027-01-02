use gpui::IntoElement;

use crate::components::blocks::ai_product_01::AiProduct01;
use crate::components::blocks::ai_product_02::AiProduct02;
use crate::components::blocks::ai_product_03::AiProduct03;
use crate::components::blocks::ai_product_04::AiProduct04;
use crate::components::blocks::ai_product_05::AiProduct05;
use crate::components::blocks::ai_product_06::AiProduct06;
use crate::components::blocks::ai_product_07::AiProduct07;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "ai-product-01",
        frame: Frame::Page,
        draw: || AiProduct01::new().into_any_element(),
    },
    Page {
        name: "ai-product-02",
        frame: Frame::Page,
        draw: || AiProduct02::new().into_any_element(),
    },
    Page {
        name: "ai-product-03",
        frame: Frame::Page,
        draw: || AiProduct03::new().into_any_element(),
    },
    Page {
        name: "ai-product-04",
        frame: Frame::Page,
        draw: || AiProduct04::new().into_any_element(),
    },
    Page {
        name: "ai-product-05",
        frame: Frame::Page,
        draw: || AiProduct05::new().into_any_element(),
    },
    Page {
        name: "ai-product-06",
        frame: Frame::Page,
        draw: || AiProduct06::new().into_any_element(),
    },
    Page {
        name: "ai-product-07",
        frame: Frame::Page,
        draw: || AiProduct07::new().into_any_element(),
    },
];

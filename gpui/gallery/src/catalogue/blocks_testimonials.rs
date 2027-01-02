use gpui::IntoElement;

use crate::components::blocks::testimonials_01::Testimonials01;
use crate::components::blocks::testimonials_02::Testimonials02;
use crate::components::blocks::testimonials_03::Testimonials03;
use crate::components::blocks::testimonials_04::Testimonials04;
use crate::components::blocks::testimonials_05::Testimonials05;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "testimonials-01",
        frame: Frame::Page,
        draw: || Testimonials01::new().into_any_element(),
    },
    Page {
        name: "testimonials-02",
        frame: Frame::Page,
        draw: || Testimonials02::new().into_any_element(),
    },
    Page {
        name: "testimonials-03",
        frame: Frame::Page,
        draw: || Testimonials03::new().into_any_element(),
    },
    Page {
        name: "testimonials-04",
        frame: Frame::Page,
        draw: || Testimonials04::new().into_any_element(),
    },
    Page {
        name: "testimonials-05",
        frame: Frame::Page,
        draw: || Testimonials05::new().into_any_element(),
    },
];

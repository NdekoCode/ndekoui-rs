use gpui::IntoElement;

use crate::components::blocks::onboarding_01::Onboarding01;
use crate::components::blocks::onboarding_02::Onboarding02;
use crate::components::blocks::onboarding_03::Onboarding03;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "onboarding-01",
        frame: Frame::Page,
        draw: || Onboarding01::new().into_any_element(),
    },
    Page {
        name: "onboarding-02",
        frame: Frame::Page,
        draw: || Onboarding02::new().into_any_element(),
    },
    Page {
        name: "onboarding-03",
        frame: Frame::Page,
        draw: || Onboarding03::new().into_any_element(),
    },
];

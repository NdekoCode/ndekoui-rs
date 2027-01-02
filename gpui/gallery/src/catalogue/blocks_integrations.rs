use gpui::IntoElement;

use crate::components::blocks::integrations_01::Integrations01;
use crate::components::blocks::integrations_02::Integrations02;
use crate::components::blocks::integrations_03::Integrations03;
use crate::components::blocks::integrations_04::Integrations04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "integrations-01",
        frame: Frame::Page,
        draw: || Integrations01::new().into_any_element(),
    },
    Page {
        name: "integrations-02",
        frame: Frame::Page,
        draw: || Integrations02::new().into_any_element(),
    },
    Page {
        name: "integrations-03",
        frame: Frame::Page,
        draw: || Integrations03::new().into_any_element(),
    },
    Page {
        name: "integrations-04",
        frame: Frame::Page,
        draw: || Integrations04::new().into_any_element(),
    },
];

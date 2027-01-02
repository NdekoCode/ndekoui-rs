use gpui::IntoElement;

use crate::components::templates::auth_flow_01::AuthFlow01;
use crate::components::templates::auth_flow_02::AuthFlow02;
use crate::components::templates::auth_flow_03::AuthFlow03;
use crate::components::templates::auth_flow_04::AuthFlow04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "auth-flow-01",
        frame: Frame::Page,
        draw: || AuthFlow01::new().into_any_element(),
    },
    Page {
        name: "auth-flow-02",
        frame: Frame::Page,
        draw: || AuthFlow02::new().into_any_element(),
    },
    Page {
        name: "auth-flow-03",
        frame: Frame::Page,
        draw: || AuthFlow03::new().into_any_element(),
    },
    Page {
        name: "auth-flow-04",
        frame: Frame::Page,
        draw: || AuthFlow04::new().into_any_element(),
    },
];

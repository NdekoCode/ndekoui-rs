use gpui::IntoElement;

use crate::components::blocks::dashboards_01::Dashboards01;
use crate::components::blocks::dashboards_02::Dashboards02;
use crate::components::blocks::dashboards_03::Dashboards03;
use crate::components::blocks::dashboards_04::Dashboards04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "dashboards-01",
        frame: Frame::Page,
        draw: || Dashboards01::new().into_any_element(),
    },
    Page {
        name: "dashboards-02",
        frame: Frame::Page,
        draw: || Dashboards02::new().into_any_element(),
    },
    Page {
        name: "dashboards-03",
        frame: Frame::Page,
        draw: || Dashboards03::new().into_any_element(),
    },
    Page {
        name: "dashboards-04",
        frame: Frame::Page,
        draw: || Dashboards04::new().into_any_element(),
    },
];

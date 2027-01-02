use gpui::IntoElement;

use crate::components::blocks::notifications_01::Notifications01;
use crate::components::blocks::notifications_02::Notifications02;
use crate::components::blocks::notifications_03::Notifications03;
use crate::components::blocks::notifications_04::Notifications04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "notifications-01",
        frame: Frame::Page,
        draw: || Notifications01::new().into_any_element(),
    },
    Page {
        name: "notifications-02",
        frame: Frame::Page,
        draw: || Notifications02::new().into_any_element(),
    },
    Page {
        name: "notifications-03",
        frame: Frame::Page,
        draw: || Notifications03::new().into_any_element(),
    },
    Page {
        name: "notifications-04",
        frame: Frame::Page,
        draw: || Notifications04::new().into_any_element(),
    },
];

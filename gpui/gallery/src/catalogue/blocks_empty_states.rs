use gpui::IntoElement;

use crate::components::blocks::empty_states_01::EmptyStates01;
use crate::components::blocks::empty_states_02::EmptyStates02;
use crate::components::blocks::empty_states_03::EmptyStates03;
use crate::components::blocks::empty_states_04::EmptyStates04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "empty-states-01",
        frame: Frame::Page,
        draw: || EmptyStates01::new().into_any_element(),
    },
    Page {
        name: "empty-states-02",
        frame: Frame::Page,
        draw: || EmptyStates02::new().into_any_element(),
    },
    Page {
        name: "empty-states-03",
        frame: Frame::Page,
        draw: || EmptyStates03::new().into_any_element(),
    },
    Page {
        name: "empty-states-04",
        frame: Frame::Page,
        draw: || EmptyStates04::new().into_any_element(),
    },
];

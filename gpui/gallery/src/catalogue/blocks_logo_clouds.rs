use gpui::IntoElement;

use crate::components::blocks::logo_clouds_01::LogoClouds01;
use crate::components::blocks::logo_clouds_02::LogoClouds02;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "logo-clouds-01",
        frame: Frame::Page,
        draw: || LogoClouds01::new().into_any_element(),
    },
    Page {
        name: "logo-clouds-02",
        frame: Frame::Page,
        draw: || LogoClouds02::new().into_any_element(),
    },
];

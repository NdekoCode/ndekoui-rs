use gpui::IntoElement;

use crate::components::trace::trace_01::Trace01;
use crate::components::trace::trace_02::Trace02;
use crate::components::trace::trace_03::Trace03;
use crate::components::trace::trace_04::Trace04;
use crate::components::trace::trace_05::Trace05;
use crate::components::trace::trace_06::Trace06;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "trace-01",
        frame: Frame::Full,
        draw: || Trace01::new().into_any_element(),
    },
    Page {
        name: "trace-02",
        frame: Frame::Full,
        draw: || Trace02::new().into_any_element(),
    },
    Page {
        name: "trace-03",
        frame: Frame::Full,
        draw: || Trace03::new().into_any_element(),
    },
    Page {
        name: "trace-04",
        frame: Frame::Wide,
        draw: || Trace04::new().into_any_element(),
    },
    Page {
        name: "trace-05",
        frame: Frame::Wide,
        draw: || Trace05::new().into_any_element(),
    },
    Page {
        name: "trace-06",
        frame: Frame::Wide,
        draw: || Trace06::new().into_any_element(),
    },
];

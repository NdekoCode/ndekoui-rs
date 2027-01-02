use gpui::IntoElement;

use crate::components::voice::voice_01::Voice01;
use crate::components::voice::voice_02::Voice02;
use crate::components::voice::voice_03::Voice03;
use crate::components::voice::voice_04::Voice04;
use crate::components::voice::voice_05::Voice05;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "voice-01",
        frame: Frame::Wide,
        draw: || Voice01::new().into_any_element(),
    },
    Page {
        name: "voice-02",
        frame: Frame::Wide,
        draw: || Voice02::new().into_any_element(),
    },
    Page {
        name: "voice-03",
        frame: Frame::Wide,
        draw: || Voice03::new().into_any_element(),
    },
    Page {
        name: "voice-04",
        frame: Frame::Wide,
        draw: || Voice04::new().into_any_element(),
    },
    Page {
        name: "voice-05",
        frame: Frame::Wide,
        draw: || Voice05::new().into_any_element(),
    },
];

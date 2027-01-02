use gpui::IntoElement;

use crate::components::signature::signature_01::Signature01;
use crate::components::signature::signature_02::Signature02;
use crate::components::signature::signature_03::Signature03;
use crate::components::signature::signature_04::Signature04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "signature-01",
        frame: Frame::Compact,
        draw: || Signature01::new().into_any_element(),
    },
    Page {
        name: "signature-02",
        frame: Frame::Compact,
        draw: || Signature02::new().into_any_element(),
    },
    Page {
        name: "signature-03",
        frame: Frame::Wide,
        draw: || Signature03::new().into_any_element(),
    },
    Page {
        name: "signature-04",
        frame: Frame::Wide,
        draw: || Signature04::new().into_any_element(),
    },
];

use gpui::IntoElement;

use crate::components::payment::payment_01::Payment01;
use crate::components::payment::payment_02::Payment02;
use crate::components::payment::payment_03::Payment03;
use crate::components::payment::payment_04::Payment04;
use crate::components::payment::payment_05::Payment05;
use crate::components::payment::payment_06::Payment06;
use crate::components::payment::payment_07::Payment07;
use crate::components::payment::payment_08::Payment08;
use crate::components::payment::payment_09::Payment09;
use crate::components::payment::payment_10::Payment10;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "payment-01",
        frame: Frame::Compact,
        draw: || Payment01::new().into_any_element(),
    },
    Page {
        name: "payment-02",
        frame: Frame::Compact,
        draw: || Payment02::new().into_any_element(),
    },
    Page {
        name: "payment-03",
        frame: Frame::Wide,
        draw: || Payment03::new().into_any_element(),
    },
    Page {
        name: "payment-04",
        frame: Frame::Compact,
        draw: || Payment04::new().into_any_element(),
    },
    Page {
        name: "payment-05",
        frame: Frame::Compact,
        draw: || Payment05::new().into_any_element(),
    },
    Page {
        name: "payment-06",
        frame: Frame::Compact,
        draw: || Payment06::new().into_any_element(),
    },
    Page {
        name: "payment-07",
        frame: Frame::Compact,
        draw: || Payment07::new().into_any_element(),
    },
    Page {
        name: "payment-08",
        frame: Frame::Compact,
        draw: || Payment08::new().into_any_element(),
    },
    Page {
        name: "payment-09",
        frame: Frame::Compact,
        draw: || Payment09::new().into_any_element(),
    },
    Page {
        name: "payment-10",
        frame: Frame::Compact,
        draw: || Payment10::new().into_any_element(),
    },
];

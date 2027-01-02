use gpui::IntoElement;

use crate::components::crypto::crypto_01::Crypto01;
use crate::components::crypto::crypto_02::Crypto02;
use crate::components::crypto::crypto_03::Crypto03;
use crate::components::crypto::crypto_04::Crypto04;
use crate::components::crypto::crypto_05::Crypto05;
use crate::components::crypto::crypto_06::Crypto06;
use crate::components::crypto::crypto_07::Crypto07;
use crate::components::crypto::crypto_08::Crypto08;
use crate::components::crypto::crypto_09::Crypto09;
use crate::components::crypto::crypto_10::Crypto10;
use crate::components::crypto::crypto_11::Crypto11;
use crate::components::crypto::crypto_12::Crypto12;
use crate::components::crypto::crypto_13::Crypto13;
use crate::components::crypto::crypto_14::Crypto14;
use crate::components::crypto::crypto_15::Crypto15;
use crate::components::crypto::crypto_16::Crypto16;
use crate::components::crypto::crypto_17::Crypto17;
use crate::components::crypto::crypto_18::Crypto18;
use crate::components::crypto::crypto_19::Crypto19;
use crate::components::crypto::crypto_20::Crypto20;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "crypto-01",
        frame: Frame::Compact,
        draw: || Crypto01::new().into_any_element(),
    },
    Page {
        name: "crypto-02",
        frame: Frame::Compact,
        draw: || Crypto02::new().into_any_element(),
    },
    Page {
        name: "crypto-03",
        frame: Frame::Compact,
        draw: || Crypto03::new().into_any_element(),
    },
    Page {
        name: "crypto-04",
        frame: Frame::Compact,
        draw: || Crypto04::new().into_any_element(),
    },
    Page {
        name: "crypto-05",
        frame: Frame::Compact,
        draw: || Crypto05::new().into_any_element(),
    },
    Page {
        name: "crypto-06",
        frame: Frame::Compact,
        draw: || Crypto06::new().into_any_element(),
    },
    Page {
        name: "crypto-07",
        frame: Frame::Compact,
        draw: || Crypto07::new().into_any_element(),
    },
    Page {
        name: "crypto-08",
        frame: Frame::Compact,
        draw: || Crypto08::new().into_any_element(),
    },
    Page {
        name: "crypto-09",
        frame: Frame::Compact,
        draw: || Crypto09::new().into_any_element(),
    },
    Page {
        name: "crypto-10",
        frame: Frame::Compact,
        draw: || Crypto10::new().into_any_element(),
    },
    Page {
        name: "crypto-11",
        frame: Frame::Compact,
        draw: || Crypto11::new().into_any_element(),
    },
    Page {
        name: "crypto-12",
        frame: Frame::Compact,
        draw: || Crypto12::new().into_any_element(),
    },
    Page {
        name: "crypto-13",
        frame: Frame::Wide,
        draw: || Crypto13::new().into_any_element(),
    },
    Page {
        name: "crypto-14",
        frame: Frame::Compact,
        draw: || Crypto14::new().into_any_element(),
    },
    Page {
        name: "crypto-15",
        frame: Frame::Compact,
        draw: || Crypto15::new().into_any_element(),
    },
    Page {
        name: "crypto-16",
        frame: Frame::Compact,
        draw: || Crypto16::new().into_any_element(),
    },
    Page {
        name: "crypto-17",
        frame: Frame::Compact,
        draw: || Crypto17::new().into_any_element(),
    },
    Page {
        name: "crypto-18",
        frame: Frame::Compact,
        draw: || Crypto18::new().into_any_element(),
    },
    Page {
        name: "crypto-19",
        frame: Frame::Compact,
        draw: || Crypto19::new().into_any_element(),
    },
    Page {
        name: "crypto-20",
        frame: Frame::Compact,
        draw: || Crypto20::new().into_any_element(),
    },
];

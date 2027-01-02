use gpui::IntoElement;

use crate::components::blocks::crypto_block_01::CryptoBlock01;
use crate::components::blocks::crypto_block_02::CryptoBlock02;
use crate::components::blocks::crypto_block_03::CryptoBlock03;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "crypto-block-01",
        frame: Frame::Page,
        draw: || CryptoBlock01::new().into_any_element(),
    },
    Page {
        name: "crypto-block-02",
        frame: Frame::Page,
        draw: || CryptoBlock02::new().into_any_element(),
    },
    Page {
        name: "crypto-block-03",
        frame: Frame::Page,
        draw: || CryptoBlock03::new().into_any_element(),
    },
];

use gpui::IntoElement;

use crate::components::blocks::trading_block_01::TradingBlock01;
use crate::components::blocks::trading_block_02::TradingBlock02;
use crate::components::blocks::trading_block_03::TradingBlock03;
use crate::components::blocks::trading_block_04::TradingBlock04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "trading-block-01",
        frame: Frame::Page,
        draw: || TradingBlock01::new().into_any_element(),
    },
    Page {
        name: "trading-block-02",
        frame: Frame::Page,
        draw: || TradingBlock02::new().into_any_element(),
    },
    Page {
        name: "trading-block-03",
        frame: Frame::Page,
        draw: || TradingBlock03::new().into_any_element(),
    },
    Page {
        name: "trading-block-04",
        frame: Frame::Page,
        draw: || TradingBlock04::new().into_any_element(),
    },
];

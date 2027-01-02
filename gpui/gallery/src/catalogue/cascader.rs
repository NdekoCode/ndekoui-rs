use gpui::IntoElement;

use crate::components::cascader::cascader_01::Cascader01;
use crate::components::cascader::cascader_02::Cascader02;
use crate::components::cascader::cascader_03::Cascader03;
use crate::components::cascader::cascader_04::Cascader04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "cascader-01",
        frame: Frame::Compact,
        draw: || Cascader01::new().into_any_element(),
    },
    Page {
        name: "cascader-02",
        frame: Frame::Compact,
        draw: || Cascader02::new().into_any_element(),
    },
    Page {
        name: "cascader-03",
        frame: Frame::Wide,
        draw: || Cascader03::new().into_any_element(),
    },
    Page {
        name: "cascader-04",
        frame: Frame::Compact,
        draw: || Cascader04::new().into_any_element(),
    },
];

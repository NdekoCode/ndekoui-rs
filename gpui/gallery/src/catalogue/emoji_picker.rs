use gpui::IntoElement;

use crate::components::emoji_picker::emoji_picker_01::EmojiPicker01;
use crate::components::emoji_picker::emoji_picker_02::EmojiPicker02;
use crate::components::emoji_picker::emoji_picker_03::EmojiPicker03;
use crate::components::emoji_picker::emoji_picker_04::EmojiPicker04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "emoji-picker-01",
        frame: Frame::Compact,
        draw: || EmojiPicker01::new().into_any_element(),
    },
    Page {
        name: "emoji-picker-02",
        frame: Frame::Compact,
        draw: || EmojiPicker02::new().into_any_element(),
    },
    Page {
        name: "emoji-picker-03",
        frame: Frame::Wide,
        draw: || EmojiPicker03::new().into_any_element(),
    },
    Page {
        name: "emoji-picker-04",
        frame: Frame::Wide,
        draw: || EmojiPicker04::new().into_any_element(),
    },
];

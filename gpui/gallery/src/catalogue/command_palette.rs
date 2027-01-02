use gpui::IntoElement;

use crate::components::command_palette::command_palette_01::CommandPalette01;
use crate::components::command_palette::command_palette_02::CommandPalette02;
use crate::components::command_palette::command_palette_03::CommandPalette03;
use crate::components::command_palette::command_palette_04::CommandPalette04;
use crate::components::command_palette::command_palette_05::CommandPalette05;
use crate::components::command_palette::command_palette_06::CommandPalette06;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "command-palette-01",
        frame: Frame::Compact,
        draw: || CommandPalette01::new().into_any_element(),
    },
    Page {
        name: "command-palette-02",
        frame: Frame::Compact,
        draw: || CommandPalette02::new().into_any_element(),
    },
    Page {
        name: "command-palette-03",
        frame: Frame::Wide,
        draw: || CommandPalette03::new().into_any_element(),
    },
    Page {
        name: "command-palette-04",
        frame: Frame::Wide,
        draw: || CommandPalette04::new().into_any_element(),
    },
    Page {
        name: "command-palette-05",
        frame: Frame::Wide,
        draw: || CommandPalette05::new().into_any_element(),
    },
    Page {
        name: "command-palette-06",
        frame: Frame::Wide,
        draw: || CommandPalette06::new().into_any_element(),
    },
];

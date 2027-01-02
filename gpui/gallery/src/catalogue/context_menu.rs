use gpui::IntoElement;

use crate::components::context_menu::context_menu_01::ContextMenu01;
use crate::components::context_menu::context_menu_02::ContextMenu02;
use crate::components::context_menu::context_menu_03::ContextMenu03;
use crate::components::context_menu::context_menu_04::ContextMenu04;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "context-menu-01",
        frame: Frame::Compact,
        draw: || ContextMenu01::new().into_any_element(),
    },
    Page {
        name: "context-menu-02",
        frame: Frame::Wide,
        draw: || ContextMenu02::new().into_any_element(),
    },
    Page {
        name: "context-menu-03",
        frame: Frame::Compact,
        draw: || ContextMenu03::new().into_any_element(),
    },
    Page {
        name: "context-menu-04",
        frame: Frame::Compact,
        draw: || ContextMenu04::new().into_any_element(),
    },
];

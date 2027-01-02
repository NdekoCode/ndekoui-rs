use gpui::IntoElement;

use crate::components::user_menu::user_menu_01::UserMenu01;
use crate::components::user_menu::user_menu_02::UserMenu02;
use crate::components::user_menu::user_menu_03::UserMenu03;
use crate::components::user_menu::user_menu_04::UserMenu04;
use crate::components::user_menu::user_menu_05::UserMenu05;
use crate::components::user_menu::user_menu_06::UserMenu06;
use crate::components::user_menu::user_menu_07::UserMenu07;
use crate::components::user_menu::user_menu_08::UserMenu08;
use crate::components::user_menu::user_menu_09::UserMenu09;
use crate::components::user_menu::user_menu_10::UserMenu10;
use crate::components::user_menu::user_menu_11::UserMenu11;
use crate::components::user_menu::user_menu_12::UserMenu12;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "user-menu-01",
        frame: Frame::Compact,
        draw: || UserMenu01::new().into_any_element(),
    },
    Page {
        name: "user-menu-02",
        frame: Frame::Compact,
        draw: || UserMenu02::new().into_any_element(),
    },
    Page {
        name: "user-menu-03",
        frame: Frame::Compact,
        draw: || UserMenu03::new().into_any_element(),
    },
    Page {
        name: "user-menu-04",
        frame: Frame::Compact,
        draw: || UserMenu04::new().into_any_element(),
    },
    Page {
        name: "user-menu-05",
        frame: Frame::Compact,
        draw: || UserMenu05::new().into_any_element(),
    },
    Page {
        name: "user-menu-06",
        frame: Frame::Compact,
        draw: || UserMenu06::new().into_any_element(),
    },
    Page {
        name: "user-menu-07",
        frame: Frame::Compact,
        draw: || UserMenu07::new().into_any_element(),
    },
    Page {
        name: "user-menu-08",
        frame: Frame::Compact,
        draw: || UserMenu08::new().into_any_element(),
    },
    Page {
        name: "user-menu-09",
        frame: Frame::Compact,
        draw: || UserMenu09::new().into_any_element(),
    },
    Page {
        name: "user-menu-10",
        frame: Frame::Compact,
        draw: || UserMenu10::new().into_any_element(),
    },
    Page {
        name: "user-menu-11",
        frame: Frame::Compact,
        draw: || UserMenu11::new().into_any_element(),
    },
    Page {
        name: "user-menu-12",
        frame: Frame::Compact,
        draw: || UserMenu12::new().into_any_element(),
    },
];

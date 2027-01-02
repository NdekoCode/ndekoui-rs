use gpui::IntoElement;

use crate::components::workspace_switcher::workspace_switcher_01::WorkspaceSwitcher01;
use crate::components::workspace_switcher::workspace_switcher_02::WorkspaceSwitcher02;
use crate::components::workspace_switcher::workspace_switcher_03::WorkspaceSwitcher03;
use crate::components::workspace_switcher::workspace_switcher_04::WorkspaceSwitcher04;
use crate::components::workspace_switcher::workspace_switcher_05::WorkspaceSwitcher05;
use crate::components::workspace_switcher::workspace_switcher_06::WorkspaceSwitcher06;
use crate::components::workspace_switcher::workspace_switcher_07::WorkspaceSwitcher07;
use crate::components::workspace_switcher::workspace_switcher_08::WorkspaceSwitcher08;
use crate::stage::{Frame, Page};

pub const PAGES: &[Page] = &[
    Page {
        name: "workspace-switcher-01",
        frame: Frame::Compact,
        draw: || WorkspaceSwitcher01::new().into_any_element(),
    },
    Page {
        name: "workspace-switcher-02",
        frame: Frame::Compact,
        draw: || WorkspaceSwitcher02::new().into_any_element(),
    },
    Page {
        name: "workspace-switcher-03",
        frame: Frame::Compact,
        draw: || WorkspaceSwitcher03::new().into_any_element(),
    },
    Page {
        name: "workspace-switcher-04",
        frame: Frame::Compact,
        draw: || WorkspaceSwitcher04::new().into_any_element(),
    },
    Page {
        name: "workspace-switcher-05",
        frame: Frame::Compact,
        draw: || WorkspaceSwitcher05::new().into_any_element(),
    },
    Page {
        name: "workspace-switcher-06",
        frame: Frame::Compact,
        draw: || WorkspaceSwitcher06::new().into_any_element(),
    },
    Page {
        name: "workspace-switcher-07",
        frame: Frame::Compact,
        draw: || WorkspaceSwitcher07::new().into_any_element(),
    },
    Page {
        name: "workspace-switcher-08",
        frame: Frame::Wide,
        draw: || WorkspaceSwitcher08::new().into_any_element(),
    },
];

use ndekoui_gpui::icons::{
    CalendarIcon, FileTextIcon, Icon, InboxIcon, SearchIcon, SettingsIcon, UsersIcon,
};
use ndekoui_gpui::prelude::*;

use crate::components::core::swap_grid::{SwapGrid, SwapGridItem, SwapGridSlots};

struct Shortcut {
    id: &'static str,
    name: &'static str,
    icon: Icon,
}

const SHORTCUTS: [Shortcut; 6] = [
    Shortcut {
        id: "inbox",
        name: "Inbox",
        icon: InboxIcon,
    },
    Shortcut {
        id: "calendar",
        name: "Calendar",
        icon: CalendarIcon,
    },
    Shortcut {
        id: "docs",
        name: "Docs",
        icon: FileTextIcon,
    },
    Shortcut {
        id: "search",
        name: "Search",
        icon: SearchIcon,
    },
    Shortcut {
        id: "people",
        name: "People",
        icon: UsersIcon,
    },
    Shortcut {
        id: "settings",
        name: "Settings",
        icon: SettingsIcon,
    },
];

const LAYOUT: [Option<&str>; 8] = [
    Some("inbox"),
    Some("calendar"),
    None,
    Some("docs"),
    Some("search"),
    None,
    Some("people"),
    Some("settings"),
];

fn first_slots() -> SwapGridSlots {
    LAYOUT.iter().map(|slot| slot.map(str::to_string)).collect()
}

fn shortcut_tile(shortcut: &Shortcut) -> AnyElement {
    let icon = (shortcut.icon)
        .draw()
        .look(Look::new().size_4())
        .into_any_element();
    div()
        .look(
            Look::new()
                .flex()
                .h_full()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_2(),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .keycap_3d()
                        .text_color(theme().muted_foreground)
                        .size_9()
                        .flex()
                        .flex_col()
                        .items_center()
                        .justify_center()
                        .rounded(theme().radius_lg),
                )
                .child(icon),
        )
        .child(
            div()
                .look(
                    Look::new()
                        .text_color(theme().foreground)
                        .text_xs()
                        .line_height(rems(1.0))
                        .font_weight(FontWeight::MEDIUM),
                )
                .child(shortcut.name),
        )
        .into_any_element()
}

fn item_of(shortcut: &Shortcut) -> SwapGridItem {
    SwapGridItem {
        id: shortcut.id.to_string(),
        label: shortcut.name.to_string(),
        content: shortcut_tile(&shortcut),
    }
}

pub struct SwapGridShortcuts {
    key: Key,
}

component!(SwapGridShortcuts);
ndekoui_gpui::default_new!(SwapGridShortcuts);

#[allow(dead_code)]
impl SwapGridShortcuts {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for SwapGridShortcuts {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items: Vec<SwapGridItem> = SHORTCUTS.iter().map(item_of).collect();
        SwapGrid::new()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .row_height(px(96.0))
            .aria_label("Home screen shortcuts")
            .items(items)
            .columns(4)
            .default_slots(first_slots())
    }
}

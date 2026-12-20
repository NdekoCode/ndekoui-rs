//! The home screen of ndekoui's Swap Grid page, as
//! `app/docs/swap-grid/swap-grid-shortcuts.tsx` draws it.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CalendarIcon, FileTextIcon, Icon, IconProps, InboxIcon, SearchIcon, SettingsIcon, UsersIcon,
};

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

fn shortcut_tile(shortcut: &Shortcut) -> Element {
    let icon = (shortcut.icon)(IconProps {
        class: Some("size-4".to_string()),
        ..IconProps::default()
    });
    rsx! {
        div { class: "flex h-full flex-col items-center justify-center gap-2",
            span { class: "keycap-3d text-muted-foreground grid size-9 place-items-center rounded-lg",
                {icon}
            }
            span { class: "text-foreground text-xs font-medium", {shortcut.name} }
        }
    }
}

fn item_of(shortcut: &Shortcut) -> SwapGridItem {
    SwapGridItem {
        id: shortcut.id.to_string(),
        label: shortcut.name.to_string(),
        content: shortcut_tile(shortcut),
    }
}

#[component]
pub fn SwapGridShortcuts() -> Element {
    let items: Vec<SwapGridItem> = SHORTCUTS.iter().map(item_of).collect();
    rsx! {
        SwapGrid {
            aria_label: "Home screen shortcuts",
            items,
            columns: 4,
            default_slots: first_slots(),
            class: "w-full max-w-md auto-rows-[96px]",
        }
    }
}

//! The home screen of ndekoui's Swap Grid page, as
//! `app/docs/swap-grid/swap-grid-shortcuts.tsx` draws it.

use leptos::prelude::*;
use ndekoui_leptos::icons::{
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

fn shortcut_tile(shortcut: &Shortcut) -> impl IntoView + use<> {
    let icon_props = IconProps::builder().class("size-4").build();
    let icon = (shortcut.icon)(icon_props);
    view! {
        <div class="flex h-full flex-col items-center justify-center gap-2">
            <span class="keycap-3d text-muted-foreground grid size-9 place-items-center rounded-lg">
                {icon}
            </span>
            <span class="text-foreground text-xs font-medium">{shortcut.name}</span>
        </div>
    }
}

fn item_of(shortcut: &'static Shortcut) -> SwapGridItem {
    SwapGridItem {
        id: shortcut.id.to_string(),
        label: shortcut.name.to_string(),
        content: (move || shortcut_tile(shortcut)).into(),
    }
}

#[component]
pub fn SwapGridShortcuts() -> impl IntoView {
    let items: Vec<SwapGridItem> = SHORTCUTS.iter().map(item_of).collect();
    view! {
        <SwapGrid
            aria_label="Home screen shortcuts"
            items=items
            columns=4
            default_slots=first_slots()
            class="w-full max-w-md auto-rows-[96px]"
        />
    }
}

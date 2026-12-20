//! The dock of links of ndekoui's Dock page, as
//! `app/docs/dock/dock-links.tsx` draws it.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    CalendarIcon, FolderIcon, HomeIcon, Icon, IconProps, InboxIcon, SearchIcon, SettingsIcon,
};

use crate::components::core::dock::{Dock, DockIcon, DockItem, DockLabel, DockSeparator};

#[derive(Clone, Copy)]
struct Place {
    title: &'static str,
    icon: Icon,
}

const PLACES: [Place; 4] = [
    Place {
        title: "Home",
        icon: HomeIcon,
    },
    Place {
        title: "Inbox",
        icon: InboxIcon,
    },
    Place {
        title: "Projects",
        icon: FolderIcon,
    },
    Place {
        title: "Calendar",
        icon: CalendarIcon,
    },
];

const TOOLS: [Place; 2] = [
    Place {
        title: "Search",
        icon: SearchIcon,
    },
    Place {
        title: "Settings",
        icon: SettingsIcon,
    },
];

const ITEM_CLASS: &str = "keycap-3d aspect-square rounded-full outline-none focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background";

const ICON_CLASS: &str = "text-muted-foreground size-full";

fn place_icon(icon: Icon) -> Element {
    icon(IconProps {
        class: Some(ICON_CLASS.to_string()),
        ..IconProps::default()
    })
}

fn dock_link(place: Place) -> Element {
    rsx! {
        DockItem { key: "{place.title}", href: "#", class: ITEM_CLASS,
            DockLabel { {place.title} }
            DockIcon { {place_icon(place.icon)} }
        }
    }
}

#[component]
pub fn DockLinks() -> Element {
    rsx! {
        div { class: "absolute bottom-2 left-1/2 max-w-full -translate-x-1/2",
            Dock {
                class: "items-end pb-3",
                item_size: 36.0,
                magnification: 64.0,
                panel_height: 58.0,
                {PLACES.into_iter().map(dock_link)}
                DockSeparator { class: "mb-1.5 h-6 self-end" }
                {TOOLS.into_iter().map(dock_link)}
            }
        }
    }
}

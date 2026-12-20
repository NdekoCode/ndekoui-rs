//! The sidebar order of ndekoui's Reorder List page, as
//! `app/docs/reorder-list/reorder-list-sidebar.tsx` draws it.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{CalendarIcon, ChartLineIcon, Icon, IconProps, InboxIcon, LayersIcon};

use crate::components::core::reorder_list::ReorderList;

#[derive(Clone, Copy)]
struct Shortcut {
    id: &'static str,
    name: &'static str,
    icon: Icon,
}

impl PartialEq for Shortcut {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

const SHORTCUTS: [Shortcut; 4] = [
    Shortcut {
        id: "inbox",
        name: "Inbox",
        icon: InboxIcon,
    },
    Shortcut {
        id: "projects",
        name: "Projects",
        icon: LayersIcon,
    },
    Shortcut {
        id: "calendar",
        name: "Calendar",
        icon: CalendarIcon,
    },
    Shortcut {
        id: "reports",
        name: "Reports",
        icon: ChartLineIcon,
    },
];

fn key_of(shortcut: Shortcut) -> String {
    shortcut.id.to_string()
}

fn label_of(shortcut: Shortcut) -> String {
    shortcut.name.to_string()
}

fn render_shortcut(shortcut: Shortcut) -> Element {
    let icon = (shortcut.icon)(IconProps {
        class: Some("size-3.5".to_string()),
        ..IconProps::default()
    });
    rsx! {
        span { class: "flex items-center gap-2.5",
            span { class: "keycap-3d text-muted-foreground grid size-7 place-items-center rounded-md",
                {icon}
            }
            span { class: "text-foreground text-[13px] font-medium", {shortcut.name} }
        }
    }
}

#[component]
pub fn ReorderListSidebar() -> Element {
    let mut shortcuts = use_signal(|| SHORTCUTS.to_vec());
    rsx! {
        div { class: "flex w-full max-w-64 flex-col gap-3",
            p { class: "text-muted-foreground text-xs", "Sidebar order" }
            ReorderList {
                aria_label: "Sidebar order",
                items: shortcuts(),
                on_reorder: move |next: Vec<Shortcut>| shortcuts.set(next),
                get_key: key_of,
                get_label: label_of,
                render_item: render_shortcut,
            }
        }
    }
}

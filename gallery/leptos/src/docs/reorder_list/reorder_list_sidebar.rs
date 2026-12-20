//! The sidebar order of ndekoui's Reorder List page, as
//! `app/docs/reorder-list/reorder-list-sidebar.tsx` draws it.

use leptos::prelude::*;
use ndekoui_leptos::icons::{CalendarIcon, ChartLineIcon, Icon, IconProps, InboxIcon, LayersIcon};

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

fn render_shortcut(shortcut: Shortcut) -> AnyView {
    let icon_props = IconProps::builder().class("size-3.5").build();
    let icon = (shortcut.icon)(icon_props);
    view! {
        <span class="flex items-center gap-2.5">
            <span class="keycap-3d text-muted-foreground grid size-7 place-items-center rounded-md">
                {icon}
            </span>
            <span class="text-foreground text-[13px] font-medium">{shortcut.name}</span>
        </span>
    }
    .into_any()
}

#[component]
pub fn ReorderListSidebar() -> impl IntoView {
    let shortcuts = RwSignal::new(SHORTCUTS.to_vec());
    let set_shortcuts = Callback::new(move |next: Vec<Shortcut>| shortcuts.set(next));
    view! {
        <div class="flex w-full max-w-64 flex-col gap-3">
            <p class="text-muted-foreground text-xs">"Sidebar order"</p>
            <ReorderList
                aria_label="Sidebar order"
                items=shortcuts
                on_reorder=set_shortcuts
                get_key=key_of
                get_label=label_of
                render_item=render_shortcut
            />
        </div>
    }
}

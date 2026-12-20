//! The dock of links of ndekoui's Dock page, as
//! `app/docs/dock/dock-links.tsx` draws it.

use leptos::prelude::*;
use ndekoui_leptos::icons::{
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

#[component]
fn DockLink(place: Place) -> impl IntoView {
    let icon_props = IconProps::builder().class(ICON_CLASS).build();
    let icon = (place.icon)(icon_props);
    view! {
        <DockItem href="#" class=ITEM_CLASS>
            <DockLabel>{place.title}</DockLabel>
            <DockIcon>{icon}</DockIcon>
        </DockItem>
    }
}

#[component]
pub fn DockLinks() -> impl IntoView {
    view! {
        <div class="absolute bottom-2 left-1/2 max-w-full -translate-x-1/2">
            <Dock class="items-end pb-3" item_size=36.0 magnification=64.0 panel_height=58.0>
                {PLACES.map(|place| view! { <DockLink place=place /> }).collect_view()}
                <DockSeparator class="mb-1.5 h-6 self-end" />
                {TOOLS.map(|place| view! { <DockLink place=place /> }).collect_view()}
            </Dock>
        </div>
    }
}

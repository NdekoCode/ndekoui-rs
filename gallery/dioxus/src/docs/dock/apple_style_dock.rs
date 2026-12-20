//! The round dock of ndekoui's Dock page, as
//! `app/docs/dock/apple-style-dock.tsx` draws it.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{
    BoxIcon, ChartLineIcon, ComponentIcon, EclipseIcon, FileTextIcon, HomeIcon, Icon, IconProps,
    MailIcon,
};

use crate::components::core::dock::{Dock, DockIcon, DockItem, DockLabel};

const ICON_CLASS: &str = "text-muted-foreground size-full";

struct Place {
    title: &'static str,
    icon: Icon,
}

const PLACES: [Place; 7] = [
    Place {
        title: "Home",
        icon: HomeIcon,
    },
    Place {
        title: "Products",
        icon: BoxIcon,
    },
    Place {
        title: "Components",
        icon: ComponentIcon,
    },
    Place {
        title: "Activity",
        icon: ChartLineIcon,
    },
    Place {
        title: "Change log",
        icon: FileTextIcon,
    },
    Place {
        title: "Email",
        icon: MailIcon,
    },
    Place {
        title: "Theme",
        icon: EclipseIcon,
    },
];

fn place_icon(icon: Icon) -> Element {
    icon(IconProps {
        class: Some(ICON_CLASS.to_string()),
        ..IconProps::default()
    })
}

#[component]
pub fn AppleStyleDock() -> Element {
    rsx! {
        div { class: "absolute bottom-2 left-1/2 max-w-full -translate-x-1/2",
            Dock { class: "items-end pb-3",
                for place in PLACES {
                    DockItem {
                        key: "{place.title}",
                        class: "keycap-3d aspect-square rounded-full",
                        DockLabel { {place.title} }
                        DockIcon { {place_icon(place.icon)} }
                    }
                }
            }
        }
    }
}

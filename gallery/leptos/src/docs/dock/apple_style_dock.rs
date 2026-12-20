//! The round dock of ndekoui's Dock page, as
//! `app/docs/dock/apple-style-dock.tsx` draws it.

use leptos::prelude::*;
use ndekoui_leptos::icons::{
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

#[component]
pub fn AppleStyleDock() -> impl IntoView {
    let items = move || {
        PLACES
            .iter()
            .map(|place| {
                let icon_props = IconProps::builder().class(ICON_CLASS).build();
                let icon = (place.icon)(icon_props);
                view! {
                    <DockItem class="keycap-3d aspect-square rounded-full">
                        <DockLabel>{place.title}</DockLabel>
                        <DockIcon>{icon}</DockIcon>
                    </DockItem>
                }
            })
            .collect_view()
    };
    view! {
        <div class="absolute bottom-2 left-1/2 max-w-full -translate-x-1/2">
            <Dock class="items-end pb-3">{items()}</Dock>
        </div>
    }
}

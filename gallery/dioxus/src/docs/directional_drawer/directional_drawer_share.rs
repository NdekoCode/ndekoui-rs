//! Ways to share a page, in a drawer that comes up from the bottom.

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{Icon, IconProps, LinkIcon, MailIcon, MessageCircleIcon, Share2Icon};

use crate::components::core::directional_drawer::{
    DirectionalDrawer, DirectionalDrawerClose, DirectionalDrawerContent,
    DirectionalDrawerDescription, DirectionalDrawerHeader, DirectionalDrawerTitle,
    DirectionalDrawerTrigger, DrawerSide,
};
use crate::components::ui::button::{ButtonSize, ButtonVariant, button_variants};

struct ShareTarget {
    name: &'static str,
    icon: Icon,
}

const TARGETS: [ShareTarget; 3] = [
    ShareTarget {
        name: "Copy link",
        icon: LinkIcon,
    },
    ShareTarget {
        name: "Send by email",
        icon: MailIcon,
    },
    ShareTarget {
        name: "Send in a message",
        icon: MessageCircleIcon,
    },
];

const ROW: &str = concat!(
    "flex w-full cursor-pointer items-center gap-3 rounded-md px-2 py-2 text-left text-[13px] outline-none ",
    "hover:bg-foreground/5 focus-visible:outline-2 focus-visible:outline-ring",
);

fn share_row(target: ShareTarget) -> Element {
    let draw_icon = target.icon;
    let icon_props = IconProps {
        class: Some("size-4".to_string()),
        ..Default::default()
    };

    rsx! {
        DirectionalDrawerClose { class: ROW,
            span { class: "keycap-3d text-muted-foreground grid size-8 place-items-center rounded-lg",
                {draw_icon(icon_props)}
            }
            span { class: "text-foreground flex-1 font-medium", {target.name} }
        }
    }
}

#[component]
pub fn DirectionalDrawerShare() -> Element {
    rsx! {
        DirectionalDrawer {
            DirectionalDrawerTrigger { class: button_variants(ButtonVariant::default(), ButtonSize::default()),
                Share2Icon {}
                "Share"
            }
            DirectionalDrawerContent {
                side: DrawerSide::Bottom,
                class: "mx-auto max-w-md gap-3 pt-8",
                DirectionalDrawerHeader {
                    DirectionalDrawerTitle { "Share Q4 planning" }
                    DirectionalDrawerDescription {
                        "People with the link can view the page and leave comments"
                    }
                }
                div { class: "flex flex-col",
                    for target in TARGETS {
                        {share_row(target)}
                    }
                }
            }
        }
    }
}

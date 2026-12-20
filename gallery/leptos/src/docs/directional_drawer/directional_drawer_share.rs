//! Ways to share a page, in a drawer that comes up from the bottom.

use leptos::prelude::*;
use ndekoui_leptos::icons::{Icon, IconProps, LinkIcon, MailIcon, MessageCircleIcon, Share2Icon};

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

#[component]
fn ShareRow(target: ShareTarget) -> impl IntoView {
    let draw_icon = target.icon;
    let icon_props = IconProps::builder().class("size-4").build();

    view! {
        <DirectionalDrawerClose class=ROW>
            <span class="keycap-3d text-muted-foreground grid size-8 place-items-center rounded-lg">
                {draw_icon(icon_props)}
            </span>
            <span class="text-foreground flex-1 font-medium">{target.name}</span>
        </DirectionalDrawerClose>
    }
}

#[component]
pub fn DirectionalDrawerShare() -> impl IntoView {
    view! {
        <DirectionalDrawer>
            <DirectionalDrawerTrigger class=button_variants(
                ButtonVariant::default(),
                ButtonSize::default(),
            )>
                <Share2Icon />
                "Share"
            </DirectionalDrawerTrigger>
            <DirectionalDrawerContent
                side=DrawerSide::Bottom
                class="mx-auto max-w-md gap-3 pt-8"
            >
                <DirectionalDrawerHeader>
                    <DirectionalDrawerTitle>"Share Q4 planning"</DirectionalDrawerTitle>
                    <DirectionalDrawerDescription>
                        "People with the link can view the page and leave comments"
                    </DirectionalDrawerDescription>
                </DirectionalDrawerHeader>
                <div class="flex flex-col">
                    {TARGETS.map(|target| view! { <ShareRow target=target /> })}
                </div>
            </DirectionalDrawerContent>
        </DirectionalDrawer>
    }
}

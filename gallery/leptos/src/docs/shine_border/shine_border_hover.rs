//! The guides of ndekoui's Shine Border page, as
//! `app/docs/shine-border/shine-border-hover.tsx` draws them.

use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowUpRightIcon, BookOpenIcon, CodeIcon, Icon, IconProps};

use crate::components::core::shine_border::{ShineBorder, ShineTrigger};

struct Guide {
    title: &'static str,
    description: &'static str,
    icon: Icon,
}

const GUIDES: [Guide; 2] = [
    Guide {
        title: "Getting started",
        description: "Install the theme and add a first component",
        icon: BookOpenIcon,
    },
    Guide {
        title: "Registry reference",
        description: "Every item, its files and what it depends on",
        icon: CodeIcon,
    },
];

fn guide_card_of(guide: Guide) -> impl IntoView {
    let icon_props = IconProps::builder().class("size-4").build();
    let icon = (guide.icon)(icon_props);

    view! {
        <a
            href="#"
            class="group bg-card hairline-ring ring-border focus-visible:outline-ring relative block rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)] transition-[scale] duration-150 ease-(--ease-out-strong) outline-none focus-visible:outline-2 focus-visible:outline-offset-2 active:scale-[0.98]"
        >
            <div class="flex items-center justify-between">
                <span class="keycap-3d text-muted-foreground flex size-8 items-center justify-center rounded-lg">
                    {icon}
                </span>
                <ArrowUpRightIcon class="text-muted-foreground group-hover:text-foreground size-4 transition-colors" />
            </div>
            <p class="mt-3 text-sm font-medium">{guide.title}</p>
            <p class="text-muted-foreground mt-0.5 text-xs">{guide.description}</p>
            <ShineBorder trigger=ShineTrigger::Hover duration=0.9 />
        </a>
    }
}

#[component]
pub fn ShineBorderHover() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-xl gap-3 p-4 sm:grid-cols-2">
            {GUIDES.map(guide_card_of).collect_view()}
        </div>
    }
}

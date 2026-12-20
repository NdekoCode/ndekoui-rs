//! The usage cards of ndekoui's Magic Card page, as
//! `app/docs/magic-card/magic-card-usage.tsx` draws them.

use leptos::prelude::*;
use ndekoui_leptos::icons::{DatabaseIcon, Icon, IconProps, UsersIcon};

use crate::components::core::magic_card::MagicCard;

struct Usage {
    title: &'static str,
    used: &'static str,
    limit: &'static str,
    share: f64,
    icon: Icon,
}

const USAGE: [Usage; 2] = [
    Usage {
        title: "Storage",
        used: "38.2 GB",
        limit: "of 100 GB",
        share: 0.38,
        icon: DatabaseIcon,
    },
    Usage {
        title: "Seats",
        used: "14",
        limit: "of 20 seats",
        share: 0.7,
        icon: UsersIcon,
    },
];

fn usage_card_of(item: Usage) -> impl IntoView {
    let share = item.share * 100.0;
    let percent = share.round();
    let bar_label = format!("{} used", item.title);
    let bar_style = format!("width:{percent}%");
    let icon_props = IconProps::builder()
        .class("text-muted-foreground size-4")
        .build();
    let icon = (item.icon)(icon_props);

    view! {
        <MagicCard class="p-4">
            <div class="flex items-center gap-2">
                {icon} <h3 class="text-sm font-medium">{item.title}</h3>
            </div>
            <p class="mt-3 text-2xl font-semibold tabular-nums">{item.used}</p>
            <p class="text-muted-foreground text-xs">{item.limit}</p>
            <div
                role="progressbar"
                aria-label=bar_label
                aria-valuenow=percent.to_string()
                aria-valuemin="0"
                aria-valuemax="100"
                class="bg-foreground/[0.06] mt-4 h-1.5 overflow-hidden rounded-full"
            >
                <div class="bg-primary h-full rounded-full" style=bar_style></div>
            </div>
        </MagicCard>
    }
}

#[component]
pub fn MagicCardUsage() -> impl IntoView {
    view! {
        <div class="grid w-full max-w-xl gap-4 p-6 sm:grid-cols-2">
            {USAGE.map(usage_card_of).collect_view()}
            <p class="text-muted-foreground text-xs sm:col-span-2">"Illustrative figures"</p>
        </div>
    }
}

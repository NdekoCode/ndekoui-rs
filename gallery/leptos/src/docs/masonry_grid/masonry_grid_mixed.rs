//! The board of a trip: photos, people, a plan and its costs, balanced over
//! three columns, as `app/docs/masonry-grid/masonry-grid-mixed.tsx` draws it.

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, SunIcon};

use crate::components::core::masonry_grid::{MasonryGrid, MasonryGridItem, MasonryGridLayout};
use crate::components::ui::avatar::Avatar;

const CARD: &str = "bg-foreground/[0.04] flex flex-col gap-2 rounded-xl p-4";

const CHECK: &str = "grid size-4 place-items-center rounded-sm";

const PLAN: &str = "Leave the harbour at 08:30, lunch at the ridge hut, and walk down before the light goes. The last ferry is at 20:10.";

struct PackedItem {
    label: &'static str,
    is_done: bool,
}

const PACKING: [PackedItem; 4] = [
    PackedItem {
        label: "Two warm layers",
        is_done: true,
    },
    PackedItem {
        label: "Ferry tickets",
        is_done: true,
    },
    PackedItem {
        label: "Long lens",
        is_done: false,
    },
    PackedItem {
        label: "Headlamp",
        is_done: false,
    },
];

fn check_tone(is_done: bool) -> &'static str {
    if is_done {
        return "bg-primary text-primary-foreground";
    }
    "hairline-ring ring-foreground/20"
}

fn photo_card(src: &'static str, title: &'static str) -> impl IntoView {
    view! {
        <figure class=cn(&[CARD, "p-2"])>
            <img
                src=src
                alt=title
                loading="lazy"
                decoding="async"
                class="aspect-[4/3] w-full rounded-lg object-cover"
            />
            <figcaption class="text-muted-foreground px-1 pb-1 text-xs">{title}</figcaption>
        </figure>
    }
}

fn member_card(name: &'static str, note: &'static str) -> impl IntoView {
    view! {
        <div class=cn(&[CARD, "flex-row items-center gap-3"])>
            <Avatar seed=name />
            <span class="flex flex-col">
                <span class="text-foreground text-[13px] font-medium">{name}</span>
                <span class="text-muted-foreground text-xs">{note}</span>
            </span>
        </div>
    }
}

fn plan_card() -> impl IntoView {
    view! {
        <div class=CARD>
            <span class="text-foreground text-sm font-medium">"Plan for Saturday"</span>
            <p class="text-muted-foreground text-[13px] leading-relaxed">{PLAN}</p>
        </div>
    }
}

fn packed_row(item: &'static PackedItem) -> impl IntoView {
    let check_class = cn(&[CHECK, check_tone(item.is_done)]);

    view! {
        <li class="text-foreground flex items-center gap-2 text-[13px]">
            <span class=check_class>
                {item.is_done.then(|| view! { <CheckIcon class="size-3" /> })}
            </span>
            {item.label}
        </li>
    }
}

fn packing_card() -> impl IntoView {
    view! {
        <div class=CARD>
            <span class="text-foreground text-sm font-medium">"Packing"</span>
            <ul class="flex flex-col gap-1.5">
                {PACKING.iter().map(packed_row).collect_view()}
            </ul>
        </div>
    }
}

fn weather_card() -> impl IntoView {
    view! {
        <div class=cn(&[CARD, "flex-row items-center gap-3"])>
            <span class="keycap-3d grid size-9 place-items-center rounded-lg">
                <SunIcon class="size-4" />
            </span>
            <span class="flex flex-col">
                <span class="text-foreground text-[13px] font-medium tabular-nums">
                    "Saturday, 17 degrees"
                </span>
                <span class="text-muted-foreground text-xs">
                    "Clear sky, light wind from the west"
                </span>
            </span>
        </div>
    }
}

fn budget_card() -> impl IntoView {
    view! {
        <div class=CARD>
            <span class="text-muted-foreground text-xs">"Shared costs"</span>
            <span class="text-foreground text-2xl font-semibold tabular-nums">"1,240"</span>
            <span class="text-muted-foreground text-xs">"Split between 4 people"</span>
        </div>
    }
}

fn items() -> Vec<MasonryGridItem> {
    vec![
        MasonryGridItem::new("ridge", || {
            photo_card("/images/scenes/scene-03.svg", "Day 3, the north ridge")
        }),
        MasonryGridItem::new("plan", plan_card),
        MasonryGridItem::new("ines", || member_card("Ines Laurent", "Joined the trip")),
        MasonryGridItem::new("packing", packing_card),
        MasonryGridItem::new("dunes", || {
            photo_card("/images/scenes/scene-06.svg", "Day 4, the dunes")
        }),
        MasonryGridItem::new("weather", weather_card),
        MasonryGridItem::new("tomas", || {
            member_card("Tomas Reyes", "Booked the lake house")
        }),
        MasonryGridItem::new("night", || {
            photo_card("/images/scenes/scene-07.svg", "Day 5, night camp")
        }),
        MasonryGridItem::new("budget", budget_card),
    ]
}

#[component]
pub fn MasonryGridMixed() -> impl IntoView {
    view! {
        <div class="w-full max-w-3xl px-4 py-8">
            <MasonryGrid
                items=items()
                layout=MasonryGridLayout::Balanced
                column_width=200.0
                max_columns=3_usize
                gap=12.0
            />
        </div>
    }
}

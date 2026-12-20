use leptos::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::cover_math::{cover_opacity_of, cover_stack_of, cover_transform_of};
use super::data::GroupCard;

const FACE: &str = "text-primary-foreground relative flex aspect-[1.586/1] w-full flex-col justify-between overflow-hidden rounded-2xl bg-(--face) p-4 shadow-[0_1px_2px_rgb(0_0_0/0.2),0_16px_32px_-12px_rgb(0_0_0/0.35)] @sm:p-5";

const COVER: &str = "absolute top-0 left-[calc(50%-var(--card-w)/2)] w-(--card-w) cursor-grab select-none active:cursor-grabbing";

/// The card shows at most this many of its members.
const SHOWN_MEMBERS: usize = 4;

/// The card's colour: its series hue, darkened.
fn face_style_of(card: &GroupCard) -> String {
    let hue = series_color_of(card.series);
    format!("--face:color-mix(in oklab, {hue} 78%, black)")
}

fn member_avatar_of(member: &'static str) -> impl IntoView + use<> {
    view! {
        <Avatar
            seed=member
            attr:role="img"
            attr:aria-label=member
            class="ring-primary-foreground/40 size-6 ring-2"
        />
    }
}

/// The face of a group's payment card: the brand, the group's name, the
/// last four digits, the first members and the card network.
#[component]
fn CardFace(card: &'static GroupCard) -> impl IntoView {
    let shown = card.members.iter().take(SHOWN_MEMBERS);
    let names = shown.copied();
    let avatars = names.map(member_avatar_of);
    let avatars = avatars.collect_view();
    view! {
        <div style=face_style_of(card) class=FACE>
            <span
                aria-hidden="true"
                class="bg-primary-foreground/10 absolute -top-10 -right-10 size-40 rounded-full"
            ></span>
            <span
                aria-hidden="true"
                class="bg-primary-foreground/[0.07] absolute -bottom-16 -left-8 size-36 rounded-full"
            ></span>
            <div class="relative flex items-center justify-between gap-3">
                <span class="flex items-center gap-2 text-sm font-semibold">
                    <span
                        aria-hidden="true"
                        class="border-primary-foreground/90 flex size-5 items-center justify-center rounded-full border-2"
                    >
                        <span class="bg-primary-foreground/90 size-1.5 rounded-full"></span>
                    </span>
                    "Tallypot"
                </span>
                <span class="text-primary-foreground/90 truncate text-xs font-medium">
                    {card.name}
                </span>
            </div>
            <div class="relative flex flex-col gap-3">
                <p class="text-primary-foreground/90 font-mono text-sm tabular-nums">
                    "•••• •••• •••• "
                    {card.last4}
                </p>
                <div class="flex items-end justify-between gap-3">
                    <div class="flex -space-x-2">{avatars}</div>
                    <BrandTile brand=card.network size=BrandTileSize::Xl title=card.network_name />
                </div>
            </div>
        </div>
    }
}

/// One card of the coverflow, placed, turned, scaled and faded by how far
/// it stands from the coverflow's `position`. A press picks it.
#[component]
pub fn CoverCard(
    card: &'static GroupCard,
    index: usize,
    #[prop(into)] position: Signal<f64>,
    #[prop(into)] is_active: Signal<bool>,
    on_pick: Callback<usize>,
) -> impl IntoView {
    let place = index as f64;
    let style = move || {
        let offset = place - position.get();
        let transform = cover_transform_of(offset);
        let opacity = cover_opacity_of(offset);
        let stack = cover_stack_of(offset);
        format!("transform:{transform};opacity:{opacity};z-index:{stack}")
    };
    let hidden = move || {
        let is_hidden = !is_active.get();
        is_hidden.to_string()
    };
    view! {
        <li style=style on:click=move |_| on_pick.run(index) aria-hidden=hidden class=COVER>
            <CardFace card=card />
        </li>
    }
}

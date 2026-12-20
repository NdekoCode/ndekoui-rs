use dioxus::prelude::*;

use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::cover_math::{cover_opacity_of, cover_stack_of, cover_transform_of};
use super::data::{GROUP_CARDS, GroupCard};

const FACE: &str = "text-primary-foreground relative flex aspect-[1.586/1] w-full flex-col justify-between overflow-hidden rounded-2xl bg-(--face) p-4 shadow-[0_1px_2px_rgb(0_0_0/0.2),0_16px_32px_-12px_rgb(0_0_0/0.35)] @sm:p-5";

const COVER: &str = "absolute top-0 left-[calc(50%-var(--card-w)/2)] w-(--card-w) cursor-grab select-none active:cursor-grabbing";

/// The card shows at most this many of its members.
const SHOWN_MEMBERS: usize = 4;

/// The card's colour: its series hue, darkened.
fn face_style_of(card: &GroupCard) -> String {
    let hue = series_color_of(card.series);
    format!("--face:color-mix(in oklab, {hue} 78%, black)")
}

/// The face of a group's payment card, the one at `index` of the groups:
/// the brand, the group's name, the last four digits, the first members
/// and the card network.
#[component]
fn CardFace(index: usize) -> Element {
    let card = &GROUP_CARDS[index];
    let face_style = face_style_of(card);
    let shown = card.members.iter().take(SHOWN_MEMBERS);
    rsx! {
        div { style: face_style, class: FACE,
            span {
                "aria-hidden": "true",
                class: "bg-primary-foreground/10 absolute -top-10 -right-10 size-40 rounded-full",
            }
            span {
                "aria-hidden": "true",
                class: "bg-primary-foreground/[0.07] absolute -bottom-16 -left-8 size-36 rounded-full",
            }
            div { class: "relative flex items-center justify-between gap-3",
                span { class: "flex items-center gap-2 text-sm font-semibold",
                    span {
                        "aria-hidden": "true",
                        class: "border-primary-foreground/90 flex size-5 items-center justify-center rounded-full border-2",
                        span { class: "bg-primary-foreground/90 size-1.5 rounded-full" }
                    }
                    "Tallypot"
                }
                span { class: "text-primary-foreground/90 truncate text-xs font-medium",
                    "{card.name}"
                }
            }
            div { class: "relative flex flex-col gap-3",
                p { class: "text-primary-foreground/90 font-mono text-sm tabular-nums",
                    "•••• •••• •••• {card.last4}"
                }
                div { class: "flex items-end justify-between gap-3",
                    div { class: "flex -space-x-2",
                        for member in shown {
                            Avatar {
                                key: "{member}",
                                seed: *member,
                                role: "img",
                                aria_label: *member,
                                class: "ring-primary-foreground/40 size-6 ring-2",
                            }
                        }
                    }
                    BrandTile {
                        brand: card.network,
                        size: BrandTileSize::Xl,
                        title: card.network_name,
                    }
                }
            }
        }
    }
}

/// One card of the coverflow, the one at `index` of the groups, placed,
/// turned, scaled and faded by how far it stands from the coverflow's
/// `position`. A press picks it.
#[component]
pub fn CoverCard(
    index: usize,
    position: Signal<f64>,
    is_active: bool,
    on_pick: EventHandler<usize>,
) -> Element {
    let place = index as f64;
    let offset = place - position();
    let transform = cover_transform_of(offset);
    let opacity = cover_opacity_of(offset);
    let stack = cover_stack_of(offset);
    let is_hidden = !is_active;
    rsx! {
        li {
            style: "transform:{transform};opacity:{opacity};z-index:{stack}",
            onclick: move |_| on_pick.call(index),
            "aria-hidden": "{is_hidden}",
            class: COVER,
            CardFace { index }
        }
    }
}

use dioxus::prelude::*;
use ndekoui_dioxus::icons::HeartIcon;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::carousel::{
    Carousel, CarouselArrows, CarouselContent, CarouselCount, CarouselDots, CarouselItem,
};
use crate::components::ui::mesh_tile::MeshTile;

const CARD: &str = "bg-card hairline-ring ring-border w-full min-w-0 max-w-sm overflow-hidden rounded-xl p-1.5 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const CAPTION: &str = "bg-card/90 absolute start-2 bottom-2 max-w-[calc(100%-1rem)] truncate rounded-md px-2 py-1 text-xs font-medium";

const ROOMS: [(&str, &str); 5] = [
    ("Living room, facing the lake", "attic living"),
    ("Kitchen with the old stove", "attic kitchen"),
    ("Bedroom under the roof", "attic bedroom"),
    ("Bathroom, round mirror", "attic bath"),
    ("Terrace, evening sun", "attic terrace"),
];

const NIGHTLY: u32 = 95;

fn save_label_of(is_saved: bool) -> &'static str {
    if is_saved {
        return "Remove from saved stays";
    }
    "Save this stay"
}

fn heart_class_of(is_saved: bool) -> &'static str {
    if is_saved {
        return "fill-current text-destructive-ink scale-110 transition-[scale] duration-150";
    }
    "transition-[scale] duration-150"
}

fn nights_text_of(nights: u32) -> String {
    let total = nights * NIGHTLY;
    match nights {
        1 => format!("1 night, ${total}"),
        _ => format!("{nights} nights, ${total}"),
    }
}

#[component]
pub fn Carousel01() -> Element {
    let mut is_saved = use_signal(|| false);
    let mut nights = use_signal(|| 2_u32);
    rsx! {
        article { aria_label: "Copper Attic", class: CARD,
            Carousel { aria_label: "Photos of Copper Attic", class: "rounded-lg",
                CarouselContent {
                    for (caption , seed) in ROOMS {
                        CarouselItem { key: "{seed}", class: "relative",
                            MeshTile { seed, class: "aspect-[4/3] h-auto w-full rounded-lg" }
                            p { class: CAPTION, "{caption}" }
                        }
                    }
                }
                div { class: "flex h-10 items-center justify-between gap-2 px-1.5 pt-1.5",
                    CarouselDots {}
                    div { class: "flex items-center gap-2",
                        CarouselCount { class: "text-muted-foreground text-xs tabular-nums" }
                        CarouselArrows {}
                    }
                }
            }
            div { class: "flex flex-col gap-3 p-2.5",
                div { class: "flex items-start justify-between gap-3",
                    div { class: "min-w-0",
                        h3 { class: "truncate text-sm font-medium", "Copper Attic" }
                        p { class: "text-muted-foreground text-xs", "Vellin Lake, sleeps 3" }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Icon,
                        aria_pressed: "{is_saved()}",
                        aria_label: save_label_of(is_saved()),
                        onclick: move |_| is_saved.toggle(),
                        HeartIcon { class: heart_class_of(is_saved()) }
                    }
                }
                div { class: "flex items-center justify-between gap-2",
                    p { "aria-live": "polite", class: "text-[13px] font-medium tabular-nums", "{nights_text_of(nights())}" }
                    div { class: "flex gap-1",
                        Button {
                            variant: ButtonVariant::Outline,
                            disabled: nights() == 1,
                            onclick: move |_| nights -= 1,
                            "One night less"
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            disabled: nights() == 14,
                            onclick: move |_| nights += 1,
                            "One more"
                        }
                    }
                }
            }
        }
    }
}

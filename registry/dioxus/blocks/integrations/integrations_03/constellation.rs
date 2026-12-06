use dioxus::prelude::*;
use ndekoui_dioxus::progress::number_text;

use crate::components::lib::brand_logos::{BrandLogo, BrandSlug};

struct Slot {
    left: &'static str,
    top: &'static str,
}

const SLOTS: &[Slot] = &[
    Slot {
        left: "50%",
        top: "50%",
    },
    Slot {
        left: "34%",
        top: "15%",
    },
    Slot {
        left: "66%",
        top: "15%",
    },
    Slot {
        left: "20%",
        top: "50%",
    },
    Slot {
        left: "80%",
        top: "50%",
    },
    Slot {
        left: "34%",
        top: "85%",
    },
    Slot {
        left: "66%",
        top: "85%",
    },
];

const FLOAT_STEP_SECONDS: f64 = 0.85;

fn float_style_of(index: i32) -> String {
    let seconds = f64::from(index) * FLOAT_STEP_SECONDS;
    format!("animation-delay:-{}s", number_text(seconds))
}

#[component]
pub fn Constellation(label: String, brands: &'static [BrandSlug]) -> Element {
    let shown = &brands[..SLOTS.len().min(brands.len())];
    rsx! {
        ul { aria_label: "{label}", class: "relative h-40 w-52",
            {
                (0..)
                    .zip(shown.iter().copied())
                    .map(|(index, brand)| {
                        let slot = &SLOTS[usize::try_from(index).unwrap_or_default()];
                        let title = brand.brand().title;
                        rsx! {
                            li {
                                key: "{index}",
                                style: "left:{slot.left};top:{slot.top}",
                                class: "absolute -translate-x-1/2 -translate-y-1/2",
                                span {
                                    style: float_style_of(index),
                                    class: "keycap-3d animate-float flex size-9 items-center justify-center rounded-full motion-reduce:animate-none",
                                    BrandLogo { brand, title: "{title}" }
                                }
                            }
                        }
                    })
            }
        }
    }
}

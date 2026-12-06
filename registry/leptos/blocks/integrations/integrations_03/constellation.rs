use leptos::prelude::*;
use ndekoui_leptos::progress::number_text;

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

fn brand_of((index, brand): (i32, BrandSlug)) -> impl IntoView + use<> {
    let slot = &SLOTS[usize::try_from(index).unwrap_or_default()];
    let title = brand.brand().title;
    let style = format!("left:{};top:{}", slot.left, slot.top);
    let style_2 = float_style_of(index);
    view! {
        <li style=style class="absolute -translate-x-1/2 -translate-y-1/2">
            <span
                style=style_2
                class="keycap-3d animate-float flex size-9 items-center justify-center rounded-full motion-reduce:animate-none"
            >
                <BrandLogo brand=brand title=title />
            </span>
        </li>
    }
}

#[component]
pub fn Constellation(label: String, brands: &'static [BrandSlug]) -> impl IntoView {
    let shown = &brands[..SLOTS.len().min(brands.len())];
    let shown_2 = (0..).zip(shown.iter().copied()).map(brand_of);
    let shown_2 = shown_2.collect_view();
    view! { <ul aria-label=label.clone() class="relative h-40 w-52">{shown_2}</ul> }
}

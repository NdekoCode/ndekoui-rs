use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

struct Swatche {
    value: &'static str,
    label: &'static str,
    color: &'static str,
}

const SWATCHES: [Swatche; 6] = [
    Swatche {
        value: "indigo",
        label: "Indigo",
        color: "var(--primary)",
    },
    Swatche {
        value: "blue",
        label: "Blue",
        color: "var(--info)",
    },
    Swatche {
        value: "green",
        label: "Green",
        color: "var(--success)",
    },
    Swatche {
        value: "amber",
        label: "Amber",
        color: "var(--warning)",
    },
    Swatche {
        value: "red",
        label: "Red",
        color: "var(--destructive)",
    },
    Swatche {
        value: "grey",
        label: "Grey",
        color: "var(--muted-foreground)",
    },
];

const SWATCH: &str = concat!(
    "size-6 bg-(--swatch) shadow-none ring-(--swatch-ring) dark:bg-(--swatch) dark:ring-(--swatch-ring) data-checked:bg-(--swatch) data-checked:ring-(--swatch-ring) ",
    "[--swatch-ring:color-mix(in_oklab,black_15%,var(--swatch))] dark:[--swatch-ring:color-mix(in_oklab,white_15%,var(--swatch))] ",
    "[&_[data-slot=radio-group-indicator]]:size-2",
);

fn swatch_of(swatch: &'static Swatche) -> impl IntoView + use<> {
    let swatch_style = format!("--swatch:{}", swatch.color);
    let value = swatch.value;
    let aria_label = swatch.label;
    view! {
        <RadioGroupItem
            value=value
            attr:aria-label=aria_label
            attr:style=swatch_style
            class=SWATCH
        />
    }
}

/// Round swatches in the theme hues for picking a label colour.
#[component]
pub fn Radio07() -> impl IntoView {
    let caption_id = use_id();
    let swatches = move || {
        let swatches = SWATCHES.iter().map(swatch_of);
        swatches.collect_view()
    };
    view! {
        <div class="flex flex-col gap-3">
            <span
                id=caption_id.clone()
                class="text-foreground text-[13px] leading-none font-medium"
            >
                "Label colour"
            </span>
            <RadioGroup
                default_value="indigo"
                attr:aria-labelledby=caption_id.clone()
                class="flex gap-1.5"
            >
                {swatches}
            </RadioGroup>
        </div>
    }
}

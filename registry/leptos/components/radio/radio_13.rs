use leptos::prelude::*;
use ndekoui_leptos::use_id;

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

struct CoreOption {
    value: &'static str,
    label: &'static str,
    disabled: Option<bool>,
}

const CORE_OPTIONS: &[CoreOption] = &[
    CoreOption {
        value: "2",
        label: "2 CPU",
        disabled: None,
    },
    CoreOption {
        value: "4",
        label: "4 CPU",
        disabled: None,
    },
    CoreOption {
        value: "6",
        label: "6 CPU",
        disabled: None,
    },
    CoreOption {
        value: "8",
        label: "8 CPU",
        disabled: None,
    },
    CoreOption {
        value: "12",
        label: "12 CPU",
        disabled: None,
    },
    CoreOption {
        value: "16",
        label: "16 CPU",
        disabled: Some(true),
    },
];

const CORE_TILE: &str = concat!(
    "relative flex cursor-pointer flex-col items-center rounded-lg bg-card px-2 py-3 text-center shadow-[0_1px_2px_rgb(0_0_0/0.04)] hairline-ring ring-border transition-[box-shadow] duration-150 ",
    "has-data-checked:shadow-[0_1px_2px_rgb(0_0_0/0.04),0_6px_16px_-8px_color-mix(in_oklab,var(--primary)_35%,transparent)] has-data-checked:ring-primary/45 ",
    "has-focus-visible:ring-[3px] has-focus-visible:ring-ring/25 ",
    "has-data-disabled:cursor-not-allowed has-data-disabled:opacity-50",
);

fn option_of(option: &'static CoreOption) -> impl IntoView + use<> {
    let value = option.value;
    view! {
        <label class=CORE_TILE>
            <RadioGroupItem
                value=value
                disabled=option.disabled.unwrap_or_default()
                class="sr-only"
            />
            <span class="text-foreground text-[13px] leading-none font-medium tabular-nums">
                {option.label}
            </span>
        </label>
    }
}

/// A grid of CPU sizes where the largest one is not available.
#[component]
pub fn Radio13() -> impl IntoView {
    let caption_id = use_id();
    let core_options = move || {
        let core_options = CORE_OPTIONS.iter().map(option_of);
        core_options.collect_view()
    };
    view! {
        <div class="flex w-full flex-col gap-3">
            <span
                id=caption_id.clone()
                class="text-foreground text-[13px] leading-none font-medium"
            >
                "CPU cores"
            </span>
            <RadioGroup
                default_value="2"
                attr:aria-labelledby=caption_id.clone()
                class="grid-cols-3 gap-2"
            >
                {core_options}
            </RadioGroup>
        </div>
    }
}

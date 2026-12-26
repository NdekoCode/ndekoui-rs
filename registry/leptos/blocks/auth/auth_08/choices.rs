#![allow(dead_code, reason = "a page uses only some of the choices")]

use leptos::prelude::*;
use ndekoui_leptos::icons::CheckIcon;

use crate::components::ui::radio_group::{RadioGroup, RadioGroupItem};

const CHIP_CHOICE: &str = "hairline-ring ring-foreground/12 bg-card text-muted-foreground hover:text-foreground has-data-checked:bg-primary/[0.08] has-data-checked:text-primary-ink has-data-checked:ring-primary/40 has-focus-visible:ring-ring/25 relative flex h-8 cursor-pointer items-center rounded-full px-3 text-[13px] font-medium transition-[background-color,color,scale] duration-150 has-focus-visible:ring-[3px] active:scale-[0.97] motion-reduce:active:scale-100";

const SWATCH: &str = "has-focus-visible:ring-ring/40 group relative flex size-7 cursor-pointer items-center justify-center rounded-full transition-[scale] duration-150 has-focus-visible:ring-[3px] active:scale-[0.94] motion-reduce:active:scale-100";

const SWATCH_CHECK: &str = "size-3.5 scale-60 text-white opacity-0 transition-[scale,opacity] duration-150 group-has-data-checked:scale-100 group-has-data-checked:opacity-100";

pub const HIDDEN_RADIO: &str = "absolute inset-0 size-full opacity-0";

pub const COLORS: [(&str, &str); 5] = [
    (
        "First colour",
        "color-mix(in oklab, var(--series-1) 82%, black)",
    ),
    (
        "Second colour",
        "color-mix(in oklab, var(--series-2) 82%, black)",
    ),
    (
        "Third colour",
        "color-mix(in oklab, var(--series-3) 82%, black)",
    ),
    (
        "Fourth colour",
        "color-mix(in oklab, var(--series-4) 82%, black)",
    ),
    (
        "Fifth colour",
        "color-mix(in oklab, var(--series-5) 82%, black)",
    ),
];

fn chip_view(option: &'static str) -> impl IntoView {
    view! {
        <label class=CHIP_CHOICE>
            <RadioGroupItem value=option class=HIDDEN_RADIO />
            {option}
        </label>
    }
}

#[component]
pub fn ChoiceChips(
    label: &'static str,
    options: &'static [&'static str],
    value: RwSignal<String>,
) -> impl IntoView {
    let chips = options.iter().copied().map(chip_view);
    view! {
        <div class="flex flex-col gap-2">
            <p class="text-[13px] font-medium">{label}</p>
            <RadioGroup
                attr:aria-label=label
                value=value
                on_value_change=move |next: String| value.set(next)
                class="flex flex-wrap gap-1.5"
            >
                {chips.collect_view()}
            </RadioGroup>
        </div>
    }
}

fn swatch_view((name, color): (&'static str, &'static str)) -> impl IntoView {
    let fill = format!("background:{color}");
    view! {
        <label class=SWATCH style=fill>
            <RadioGroupItem value=color attr:aria-label=name class=HIDDEN_RADIO />
            <CheckIcon class=SWATCH_CHECK stroke_width=2.5 />
        </label>
    }
}

#[component]
pub fn ColorChoice(label: &'static str, value: RwSignal<String>) -> impl IntoView {
    let swatches = COLORS.into_iter().map(swatch_view);
    view! {
        <div class="flex flex-col gap-2">
            <p class="text-[13px] font-medium">{label}</p>
            <RadioGroup
                attr:aria-label=label
                value=value
                on_value_change=move |next: String| value.set(next)
                class="flex flex-wrap gap-2"
            >
                {swatches.collect_view()}
            </RadioGroup>
        </div>
    }
}

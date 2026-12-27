use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowUpDownIcon, CheckIcon, XIcon};

use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::color_picker::{Color, ColorPicker};
use crate::components::input::Input;
use crate::components::popover::{Popover, PopoverContent, PopoverTrigger};

use self::parts::surface::{CARD, CHIP, ENTER, fill_style_of, ratio_text_of};

const CHIP_BUTTON: &str =
    "focus-visible:ring-ring/40 size-8 cursor-pointer outline-none focus-visible:ring-[3px]";

const PASS: &str = "bg-success/10 text-success-foreground flex size-5 items-center justify-center rounded-full [&_svg]:size-3";

const FAIL: &str = "bg-destructive/10 text-destructive-ink flex size-5 items-center justify-center rounded-full [&_svg]:size-3";

struct Rule {
    label: &'static str,
    hint: &'static str,
    minimum: f64,
}

static RULES: [Rule; 4] = [
    Rule {
        label: "Body text, AA",
        hint: "4.5 to 1",
        minimum: 4.5,
    },
    Rule {
        label: "Body text, AAA",
        hint: "7 to 1",
        minimum: 7.0,
    },
    Rule {
        label: "Large text, AA",
        hint: "3 to 1, from 24 px",
        minimum: 3.0,
    },
    Rule {
        label: "Icons and borders",
        hint: "3 to 1",
        minimum: 3.0,
    },
];

fn first_ink() -> Color {
    Color::from_rgb(148, 113, 32)
}

fn first_ground() -> Color {
    Color::from_rgb(254, 249, 231)
}

fn at_lightness(ink: Color, lightness: f64) -> Color {
    let [hue, saturation, _] = ink.hsl();
    Color::from_hsl(hue, saturation, lightness)
}

fn suggestion_for(ink: Color, ground: Color) -> Option<Color> {
    let is_enough = ink.contrast_with(ground) >= 4.5;
    if is_enough {
        return None;
    }
    let [_, _, start] = ink.hsl();
    let mut distances = 1..=100;
    distances.find_map(|distance| {
        let gap = f64::from(distance) / 100.0;
        let darker = at_lightness(ink, (start - gap).max(0.0));
        let lighter = at_lightness(ink, (start + gap).min(1.0));
        let candidates = [darker, lighter];
        candidates
            .into_iter()
            .find(|color| color.contrast_with(ground) >= 4.5)
    })
}

fn sample_style_of(ink: Color, ground: Color) -> String {
    let fill = fill_style_of(ground);
    let hex = ink.hex();
    format!("{fill};color:{hex}")
}

#[component]
fn ColorInput(label: &'static str, value: Color, on_change: EventHandler<Color>) -> Element {
    let mut draft = use_signal(|| None::<String>);
    let shown = draft().unwrap_or(value.hex());
    let is_wrong = Color::parse(&shown).is_none();
    rsx! {
        div { class: "flex flex-col gap-1.5",
            span { class: "text-[13px] font-medium", {label} }
            div { class: "flex gap-2",
                Popover {
                    PopoverTrigger { class: cn(&[CHIP, CHIP_BUTTON]), style: fill_style_of(value), aria_label: "Choose the {label}" }
                    PopoverContent { class: "w-72 p-3",
                        ColorPicker { value, show_alpha: false, on_value_change: move |next| on_change.call(next) }
                    }
                }
                Input {
                    class: "min-w-0 flex-1 tabular-nums",
                    aria_label: "{label} as a hex value",
                    aria_invalid: "{is_wrong}",
                    "spellcheck": "false",
                    value: shown,
                    on_value_change: move |next: String| {
                        if let Some(color) = Color::parse(&next) {
                            on_change.call(color);
                        }
                        draft.set(Some(next));
                    },
                    onblur: move |_| draft.set(None),
                }
            }
        }
    }
}

#[component]
pub fn ColorPicker08() -> Element {
    let mut ink = use_signal(first_ink);
    let mut ground = use_signal(first_ground);
    let ratio = ink().contrast_with(ground());
    let suggestion = suggestion_for(ink(), ground());
    let swap = move |_| {
        let previous = *ink.peek();
        let next = *ground.peek();
        ink.set(next);
        ground.set(previous);
    };
    rsx! {
        section { aria_label: "Contrast checker", class: cn(&[CARD, "flex w-full max-w-md flex-col gap-5 p-4"]),
            div { class: "hairline-ring ring-foreground/10 flex flex-col gap-1 rounded-lg px-5 py-6 transition-colors duration-150", style: sample_style_of(ink(), ground()),
                p { class: "text-2xl font-semibold", "Opening hours" }
                p { class: "text-sm", "Monday to Friday from nine to seven, and on Saturday until noon." }
            }
            div { class: "flex items-end gap-2 max-sm:flex-col max-sm:items-stretch",
                div { class: "min-w-0 flex-1",
                    ColorInput { label: "Text", value: ink(), on_change: move |next| ink.set(next) }
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Icon,
                    class: "text-muted-foreground max-sm:self-center sm:[&_svg]:rotate-90",
                    aria_label: "Swap the two colors",
                    onclick: swap,
                    ArrowUpDownIcon {}
                }
                div { class: "min-w-0 flex-1",
                    ColorInput { label: "Background", value: ground(), on_change: move |next| ground.set(next) }
                }
            }
            div { class: "flex items-baseline justify-between gap-3",
                span { class: "text-muted-foreground text-xs", "Contrast ratio" }
                span { role: "status", class: "text-2xl font-semibold tabular-nums", {ratio_text_of(ratio)} }
            }
            ul { class: "flex flex-col gap-2.5",
                for rule in RULES.iter() {
                    li { key: "{rule.label}", class: "flex items-center gap-2.5 text-[13px]",
                        if ratio >= rule.minimum {
                            span { class: PASS, role: "img", aria_label: "Passes",
                                CheckIcon {}
                            }
                        } else {
                            span { class: FAIL, role: "img", aria_label: "Fails",
                                XIcon {}
                            }
                        }
                        span { {rule.label} }
                        span { class: "text-muted-foreground ml-auto text-xs tabular-nums", {rule.hint} }
                    }
                }
            }
            if let Some(color) = suggestion {
                div { class: cn(&[ENTER, "bg-foreground/[0.03] flex items-center gap-3 rounded-lg p-2.5"]),
                    span { class: cn(&[CHIP, "size-7"]), style: fill_style_of(color) }
                    span { class: "min-w-0 flex-1 text-xs text-pretty tabular-nums", "The nearest text color that passes AA is {color.hex()}" }
                    Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm, onclick: move |_| ink.set(color), "Use it" }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

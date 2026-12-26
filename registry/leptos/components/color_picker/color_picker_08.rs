use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ArrowUpDownIcon, CheckIcon, XIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::color_picker::{Color, ColorPicker};
use crate::components::ui::input::Input;
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTrigger};

use super::parts::surface::{CARD, CHIP, ENTER, fill_style_of, ratio_text_of};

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
fn ColorInput(label: &'static str, value: RwSignal<Color>) -> impl IntoView {
    let draft = RwSignal::new(None::<String>);
    let shown = Signal::derive(move || draft.get().unwrap_or(value.get().hex()));
    let is_wrong = move || shown.with(|text| Color::parse(text).is_none());
    let write = move |next: String| {
        if let Some(color) = Color::parse(&next) {
            value.set(color);
        }
        draft.set(Some(next));
    };
    view! {
        <div class="flex flex-col gap-1.5">
            <span class="text-[13px] font-medium">{label}</span>
            <div class="flex gap-2">
                <Popover>
                    <PopoverTrigger
                        class=cn(&[CHIP, CHIP_BUTTON])
                        attr:style=move || fill_style_of(value.get())
                        attr:aria-label=format!("Choose the {label}")
                    />
                    <PopoverContent class="w-72 p-3">
                        <ColorPicker
                            value=value
                            show_alpha=false
                            on_value_change=move |next: Color| value.set(next)
                        />
                    </PopoverContent>
                </Popover>
                <Input
                    class="min-w-0 flex-1 tabular-nums"
                    attr:aria-label=format!("{label} as a hex value")
                    attr:aria-invalid=move || is_wrong().to_string()
                    attr:spellcheck="false"
                    value=shown
                    on_value_change=write
                    on:blur=move |_| draft.set(None)
                />
            </div>
        </div>
    }
}

fn mark_view(is_passing: bool) -> AnyView {
    if is_passing {
        return view! {
            <span class=PASS role="img" aria-label="Passes">
                <CheckIcon />
            </span>
        }
        .into_any();
    }
    view! {
        <span class=FAIL role="img" aria-label="Fails">
            <XIcon />
        </span>
    }
    .into_any()
}

#[component]
pub fn ColorPicker08() -> impl IntoView {
    let ink = RwSignal::new(first_ink());
    let ground = RwSignal::new(first_ground());
    let ratio = Memo::new(move |_| ink.get().contrast_with(ground.get()));
    let suggestion = Memo::new(move |_| suggestion_for(ink.get(), ground.get()));
    let swap = move |_: ev::MouseEvent| {
        let previous = ink.get_untracked();
        ink.set(ground.get_untracked());
        ground.set(previous);
    };
    let rule_view = move |rule: &'static Rule| {
        view! {
            <li class="flex items-center gap-2.5 text-[13px]">
                {move || mark_view(ratio.get() >= rule.minimum)}
                <span>{rule.label}</span>
                <span class="text-muted-foreground ml-auto text-xs tabular-nums">
                    {rule.hint}
                </span>
            </li>
        }
    };
    let rules = RULES.iter().map(rule_view).collect_view();
    let advice = move || {
        let color = suggestion.get()?;
        let advice = view! {
            <div class=cn(
                &[ENTER, "bg-foreground/[0.03] flex items-center gap-3 rounded-lg p-2.5"],
            )>
                <span class=cn(&[CHIP, "size-7"]) style=fill_style_of(color)></span>
                <span class="min-w-0 flex-1 text-xs text-pretty tabular-nums">
                    "The nearest text color that passes AA is " {color.hex()}
                </span>
                <Button
                    variant=ButtonVariant::Outline
                    size=ButtonSize::Sm
                    on_click=move |_: ev::MouseEvent| ink.set(color)
                >
                    "Use it"
                </Button>
            </div>
        };
        Some(advice)
    };
    view! {
        <section
            aria-label="Contrast checker"
            class=cn(&[CARD, "flex w-full max-w-md flex-col gap-5 p-4"])
        >
            <div
                class="hairline-ring ring-foreground/10 flex flex-col gap-1 rounded-lg px-5 py-6 transition-colors duration-150"
                style=move || sample_style_of(ink.get(), ground.get())
            >
                <p class="text-2xl font-semibold">"Opening hours"</p>
                <p class="text-sm">
                    "Monday to Friday from nine to seven, and on Saturday until noon."
                </p>
            </div>
            <div class="flex items-end gap-2 max-sm:flex-col max-sm:items-stretch">
                <div class="min-w-0 flex-1">
                    <ColorInput label="Text" value=ink />
                </div>
                <Button
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::Icon
                    class="text-muted-foreground max-sm:self-center sm:[&_svg]:rotate-90"
                    attr:aria-label="Swap the two colors"
                    on_click=swap
                >
                    <ArrowUpDownIcon />
                </Button>
                <div class="min-w-0 flex-1">
                    <ColorInput label="Background" value=ground />
                </div>
            </div>
            <div class="flex items-baseline justify-between gap-3">
                <span class="text-muted-foreground text-xs">"Contrast ratio"</span>
                <span role="status" class="text-2xl font-semibold tabular-nums">
                    {move || ratio_text_of(ratio.get())}
                </span>
            </div>
            <ul class="flex flex-col gap-2.5">{rules}</ul>
            {advice}
        </section>
    }
}

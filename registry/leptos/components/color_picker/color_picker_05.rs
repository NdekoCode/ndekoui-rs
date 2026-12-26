use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::ChevronDownIcon;

use crate::components::ui::color_picker::{Color, ColorPicker};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::popover::{Popover, PopoverContent, PopoverTrigger};

use super::parts::surface::{CARD, CHIP, fill_style_of, grade_of, ratio_text_of};

const STEPS: [(u32, f64); 11] = [
    (50, 0.97),
    (100, 0.93),
    (200, 0.86),
    (300, 0.76),
    (400, 0.65),
    (500, 0.55),
    (600, 0.46),
    (700, 0.38),
    (800, 0.30),
    (900, 0.22),
    (950, 0.14),
];

const BASE: &str = "bg-card hairline-ring ring-foreground/12 hover:bg-foreground/[0.02] focus-visible:ring-ring/30 flex h-8 cursor-pointer items-center gap-2 rounded-md px-2.5 text-[13px] tabular-nums outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const STEP: &str = "focus-visible:ring-ring/60 flex h-20 min-w-0 flex-1 cursor-pointer flex-col justify-between p-1.5 text-left text-[11px] tabular-nums outline-none focus-visible:z-10 focus-visible:ring-[3px] aria-pressed:grow-[2] max-sm:h-10 max-sm:flex-none max-sm:flex-row max-sm:items-center max-sm:px-3";

const WHITE: Color = Color::new(0.0, 0.0, 1.0);

const BLACK: Color = Color::new(0.0, 0.0, 0.0);

#[derive(Clone, Copy, Debug, PartialEq)]
struct Shade {
    step: u32,
    color: Color,
}

fn softened(saturation: f64, lightness: f64) -> f64 {
    let distance = (lightness - 0.5).abs() / 0.5;
    saturation * (1.0 - distance * 0.25)
}

fn palette_of(base: Color) -> Vec<Shade> {
    let [hue, saturation, _] = base.hsl();
    let steps = STEPS.into_iter();
    steps
        .map(|(step, lightness)| Shade {
            step,
            color: Color::from_hsl(hue, softened(saturation, lightness), lightness),
        })
        .collect()
}

fn shade_at(base: Color, step: u32) -> Shade {
    let palette = palette_of(base);
    let found = palette.iter().find(|shade| shade.step == step).copied();
    found.unwrap_or(Shade { step, color: base })
}

fn step_style_of(shade: Shade) -> String {
    let fill = fill_style_of(shade.color);
    let ink = shade.color.ink();
    format!("{fill};color:{ink}")
}

fn variables_of(base: Color) -> String {
    let palette = palette_of(base);
    let lines: Vec<String> = palette
        .iter()
        .map(|shade| {
            let step = shade.step;
            let hex = shade.color.hex();
            format!("--brand-{step}: {hex};")
        })
        .collect();
    lines.join("\n")
}

fn comparisons_of(color: Color) -> [(&'static str, Color, f64); 2] {
    [
        ("On white", WHITE, color.contrast_with(WHITE)),
        ("On black", BLACK, color.contrast_with(BLACK)),
    ]
}

fn sample_style_of(ink: Color, ground: Color) -> String {
    let fill = fill_style_of(ground);
    let hex = ink.hex();
    format!("{fill};color:{hex}")
}

#[component]
pub fn ColorPicker05() -> impl IntoView {
    let base = RwSignal::new(Color::from_rgb(15, 118, 110));
    let step = RwSignal::new(600_u32);
    let shade = Memo::new(move |_| shade_at(base.get(), step.get()));
    let variables = Signal::derive(move || variables_of(base.get()));
    let shade_view = move |(own_step, _): (u32, f64)| {
        let own = Memo::new(move |_| shade_at(base.get(), own_step));
        view! {
            <button
                type="button"
                class=STEP
                style=move || step_style_of(own.get())
                aria-pressed=move || (step.get() == own_step).to_string()
                aria-label=move || format!("Step {own_step}, {}", own.get().color.hex())
                on:click=move |_| step.set(own_step)
            >
                <span>{own_step}</span>
                <span class="sm:sr-only">{move || own.get().color.hex()}</span>
            </button>
        }
    };
    let shades = STEPS.into_iter().map(shade_view).collect_view();
    let comparisons = move || {
        let color = shade.get().color;
        let views = comparisons_of(color).map(|(label, ground, ratio)| {
            view! {
                <div
                    class="hairline-ring ring-foreground/10 flex items-center justify-between gap-2 rounded-lg px-3 py-2"
                    style=sample_style_of(color, ground)
                >
                    <span class="text-sm font-medium">{label}</span>
                    <span class="flex flex-col text-right text-xs tabular-nums">
                        <span>{ratio_text_of(ratio)}</span>
                        <span>{grade_of(ratio)}</span>
                    </span>
                </div>
            }
        });
        views.into_iter().collect_view()
    };
    view! {
        <section
            aria-label="Palette from one color"
            class=cn(&[CARD, "flex w-full max-w-3xl flex-col gap-4 p-4"])
        >
            <div class="flex items-center gap-2">
                <Popover>
                    <PopoverTrigger
                        class=BASE
                        attr:aria-label=move || format!("Base color {}", base.get().hex())
                    >
                        <span
                            class=cn(&[CHIP, "size-4 rounded-[4px]"])
                            style=move || fill_style_of(base.get())
                        ></span>
                        {move || base.get().hex()}
                        <ChevronDownIcon class="text-muted-foreground size-3.5" />
                    </PopoverTrigger>
                    <PopoverContent class="w-72 p-3">
                        <ColorPicker
                            value=base
                            on_value_change=move |next: Color| base.set(next)
                            show_alpha=false
                        />
                    </PopoverContent>
                </Popover>
                <span class="text-muted-foreground text-xs">"Base color"</span>
                <CopyButton
                    class="ml-auto"
                    text=variables
                    label="Copy the palette as CSS variables"
                />
            </div>
            <div class="hairline-ring ring-foreground/10 flex overflow-hidden rounded-lg max-sm:flex-col">
                {shades}
            </div>
            <div class="grid gap-2 sm:grid-cols-[auto_1fr_1fr]" aria-live="polite">
                <div class="flex min-w-36 items-center gap-2.5 p-2">
                    <span
                        class=cn(&[CHIP, "size-9"])
                        style=move || fill_style_of(shade.get().color)
                    ></span>
                    <div class="flex flex-col text-xs tabular-nums">
                        <span class="text-[13px] font-medium">
                            "Step " {move || shade.get().step}
                        </span>
                        <span class="text-muted-foreground">
                            {move || shade.get().color.hex()}
                        </span>
                    </div>
                </div>
                {comparisons}
            </div>
        </section>
    }
}

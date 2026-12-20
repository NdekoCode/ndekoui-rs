//! The slider that picks a hue on a track of every hue, as `hue-slider.tsx`
//! draws it.

use leptos::prelude::*;
use ndekoui_leptos::slider::{Slider as SliderPrimitive, SliderControl, SliderThumb, SliderTrack};

use super::model::share::MAX_HUE;

const LARGE_STEP: f64 = 15.0;

const TRACK: &str = "hairline-ring ring-foreground/10 relative h-2.5 w-full grow rounded-full bg-[linear-gradient(to_right,hsl(0_82%_54%),hsl(30_82%_54%),hsl(60_82%_54%),hsl(90_82%_54%),hsl(120_82%_54%),hsl(150_82%_54%),hsl(180_82%_54%),hsl(210_82%_54%),hsl(240_82%_54%),hsl(270_82%_54%),hsl(300_82%_54%),hsl(330_82%_54%),hsl(359_82%_54%))]";

/// The headless thumb writes its own `style` to sit at its value, so its
/// colour comes from `--thumb-hue`, which the root sets. The focus is on the
/// input inside the thumb: `has-focus-visible` shows it, where ndekoui's
/// `focus-visible` never matches.
const THUMB: &str = "block size-5 shrink-0 rounded-full bg-[hsl(var(--thumb-hue)_82%_54%)] shadow-[0_1px_3px_rgb(0_0_0/0.3)] ring-2 ring-white outline-none transition-[scale] duration-150 ease-(--ease-out-strong) data-dragging:scale-110 has-focus-visible:outline-2 has-focus-visible:outline-offset-2 has-focus-visible:outline-solid has-focus-visible:outline-ring";

/// The slider only gives whole steps between 0 and `MAX_HUE`.
#[allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is a whole number from 0 to 359"
)]
fn hue_from(value: f64) -> u16 {
    value as u16
}

fn value_text_of((_formatted, value, _index): (String, f64, usize)) -> String {
    format!("{value} degrees")
}

#[component]
pub fn HueSlider(
    #[prop(into)] hue: Signal<u16>,
    #[prop(into)] on_hue_change: Callback<u16>,
) -> impl IntoView {
    let values = Signal::derive(move || {
        let value = f64::from(hue.get());
        Some(vec![value])
    });
    let root_style = move || format!("--thumb-hue:{}", hue.get());
    let change_hue = move |next_values: Vec<f64>| {
        let Some(value) = next_values.first() else {
            return;
        };
        on_hue_change.run(hue_from(*value));
    };
    view! {
        <SliderPrimitive
            value=values
            on_value_change=change_hue
            min=0.0
            max=f64::from(MAX_HUE)
            step=1.0
            large_step=LARGE_STEP
            attr:style=root_style
        >
            <SliderControl class="relative flex w-full touch-none items-center py-2 select-none">
                <SliderTrack class=TRACK>
                    <SliderThumb aria_label="Hue" value_text=value_text_of class=THUMB />
                </SliderTrack>
            </SliderControl>
        </SliderPrimitive>
    }
}

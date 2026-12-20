//! The presets as swatches to pick, as `theme-gallery.tsx` draws them.

use leptos::prelude::*;
use ndekoui_leptos::radio_group::{Radio as RadioPrimitive, RadioGroup as RadioGroupPrimitive};

use super::miniature::ThemeMiniature;
use super::model::presets::{PRESETS, Preset, preset_of};

const SWATCH: &str = "bg-card hairline-ring ring-border flex cursor-pointer flex-col gap-2 rounded-xl p-1.5 text-start shadow-[0_1px_2px_rgb(0_0_0/0.04)] outline-none transition-[box-shadow,scale] duration-150 ease-(--ease-out-strong) active:scale-[0.98] data-checked:ring-foreground/50 data-checked:ring-2 focus-visible:outline-ring focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-solid";

fn swatch_of(preset: &'static Preset) -> impl IntoView {
    view! {
        <RadioPrimitive value=preset.name class=SWATCH>
            <ThemeMiniature scope=preset.name />
            <span class="px-1 pb-0.5 text-[13px] font-medium">{preset.title}</span>
        </RadioPrimitive>
    }
}

#[component]
pub fn PresetGallery(
    /// The swatch that is picked, or an empty name for none. With `None`,
    /// the radio group would keep the last one it picked.
    picked_name: Signal<String>,
    #[prop(into)] on_pick: Callback<&'static Preset>,
) -> impl IntoView {
    let pick = move |name: String| {
        let Some(preset) = preset_of(&name) else {
            return;
        };
        on_pick.run(preset);
    };
    // Drawn inside the group, where each swatch finds it.
    let swatches = || PRESETS.iter().map(swatch_of).collect_view();
    view! {
        <RadioGroupPrimitive
            attr:aria-label="Themes"
            value=picked_name
            on_value_change=pick
            class="grid grid-cols-3 gap-2"
        >
            {swatches()}
        </RadioGroupPrimitive>
    }
}

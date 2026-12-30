use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::radio_group::{Radio as RadioPrimitive, RadioGroup as RadioGroupPrimitive};

use super::miniature::ThemeMiniature;
use super::model::presets::{PRESETS, Preset, preset_of};
use crate::site::tray_style::{TRAY, TRAY_CELL};

// NOTE: ten themes in rows of three, so the first one takes a row of its own and no row ends on a hole.
const SWATCH: &str = "flex cursor-pointer flex-col gap-2 p-2 text-start outline-none first:col-span-full transition-[box-shadow,scale] duration-150 ease-(--ease-out-strong) active:scale-[0.98] data-checked:ring-foreground/50 data-checked:ring-2 focus-visible:outline-ring focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-solid";

#[component]
pub fn PresetGallery(picked_name: &'static str, on_pick: EventHandler<&'static Preset>) -> Element {
    let pick = move |name: String| {
        let Some(preset) = preset_of(&name) else {
            return;
        };
        on_pick.call(preset);
    };
    let gallery_class = cn(&[TRAY, "grid grid-cols-3 gap-1.5"]);
    let swatch_class = cn(&[TRAY_CELL, SWATCH]);
    rsx! {
        RadioGroupPrimitive {
            aria_label: "Themes",
            value: picked_name,
            on_value_change: pick,
            class: gallery_class,
            for preset in PRESETS.iter() {
                RadioPrimitive {
                    key: "{preset.name}",
                    value: preset.name,
                    class: "{swatch_class}",
                    ThemeMiniature { scope: preset.name, class: "rounded-[0.875rem]" }
                    span { class: "px-1.5 pb-1 text-[13px] font-medium", "{preset.title}" }
                }
            }
        }
    }
}

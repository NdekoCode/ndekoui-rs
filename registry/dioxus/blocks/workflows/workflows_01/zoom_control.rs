use dioxus::prelude::*;
use ndekoui_dioxus::icons::{MaximizeIcon, MinusIcon, PlusIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::use_pan_zoom::{CanvasView, MAX_ZOOM, MIN_ZOOM, percent_of};

const ZOOM_STEP: f64 = 1.25;

const GROUP: &str = "bg-card hairline-ring ring-border absolute bottom-3 left-3 flex items-center gap-0.5 rounded-full p-0.5 shadow-[0_1px_2px_rgb(0_0_0/0.05)]";

/// It sits on the canvas and is the only part that draws again while the zoom changes.
/// `subject` is what Fit brings into view, for its accessible name.
#[component]
pub fn ZoomControl(view: CanvasView, subject: &'static str) -> Element {
    let percent = view.percent();
    let smallest = percent_of(MIN_ZOOM);
    let largest = percent_of(MAX_ZOOM);
    let is_smallest = percent <= smallest;
    let is_largest = percent >= largest;
    let reset_label = format!("Zoom {percent}%. Reset to 100%");
    let fit_label = format!("Fit {subject} in view");
    rsx! {
        div { role: "group", "aria-label": "Zoom", class: GROUP,
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Zoom out",
                disabled: is_smallest,
                focusable_when_disabled: true,
                onclick: move |_| view.zoom_step(1.0 / ZOOM_STEP),
                class: "rounded-full",
                MinusIcon {}
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                aria_label: reset_label,
                onclick: move |_| view.zoom_to(1.0),
                class: "w-12 rounded-full px-0 tabular-nums",
                "{percent}%"
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: "Zoom in",
                disabled: is_largest,
                focusable_when_disabled: true,
                onclick: move |_| view.zoom_step(ZOOM_STEP),
                class: "rounded-full",
                PlusIcon {}
            }
            Button {
                r#type: "button",
                variant: ButtonVariant::Ghost,
                size: ButtonSize::IconSm,
                aria_label: fit_label,
                onclick: move |_| view.fit(),
                class: "rounded-full",
                MaximizeIcon {}
            }
        }
    }
}

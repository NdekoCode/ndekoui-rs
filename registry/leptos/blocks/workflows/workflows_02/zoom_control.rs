use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{MaximizeIcon, MinusIcon, PlusIcon};

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::use_pan_zoom::{CanvasView, MAX_ZOOM, MIN_ZOOM, percent_of};

const ZOOM_STEP: f64 = 1.25;

const GROUP: &str = "bg-card hairline-ring ring-border absolute bottom-3 left-3 flex items-center gap-0.5 rounded-full p-0.5 shadow-[0_1px_2px_rgb(0_0_0/0.05)]";

/// It sits on the canvas and is the only part that draws again while the zoom changes.
/// `subject` is what Fit brings into view, for its accessible name.
#[component]
pub fn ZoomControl(view: CanvasView, subject: &'static str) -> impl IntoView {
    let is_smallest = Signal::derive(move || {
        let smallest = percent_of(MIN_ZOOM);
        view.percent() <= smallest
    });
    let is_largest = Signal::derive(move || {
        let largest = percent_of(MAX_ZOOM);
        view.percent() >= largest
    });
    let reset_label = move || {
        let percent = view.percent();
        format!("Zoom {percent}%. Reset to 100%")
    };
    let fit_label = format!("Fit {subject} in view");
    let zoom_out = move |_: ev::MouseEvent| view.zoom_step(1.0 / ZOOM_STEP);
    let reset = move |_: ev::MouseEvent| view.zoom_to(1.0);
    let zoom_in = move |_: ev::MouseEvent| view.zoom_step(ZOOM_STEP);
    let fit = move |_: ev::MouseEvent| view.fit();
    view! {
        <div role="group" aria-label="Zoom" class=GROUP>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Zoom out"
                disabled=is_smallest
                focusable_when_disabled=true
                on_click=zoom_out
                class="rounded-full"
            >
                <MinusIcon />
            </Button>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::Sm
                attr:aria-label=reset_label
                on_click=reset
                class="w-12 rounded-full px-0 tabular-nums"
            >
                {move || view.percent()}
                "%"
            </Button>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label="Zoom in"
                disabled=is_largest
                focusable_when_disabled=true
                on_click=zoom_in
                class="rounded-full"
            >
                <PlusIcon />
            </Button>
            <Button
                r#type="button"
                variant=ButtonVariant::Ghost
                size=ButtonSize::IconSm
                attr:aria-label=fit_label
                on_click=fit
                class="rounded-full"
            >
                <MaximizeIcon />
            </Button>
        </div>
    }
}

#![allow(dead_code, reason = "each chart uses only some of the plot pieces")]

use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use super::axis::{AxisLabel, CategoryAxis, GridLines, LabelAlign, ValueAxis};
use super::format::{js_number, px_of};
use super::path::VIEW_WIDTH;
use super::scale::Scale;
use super::use_plot_width::PlotWidth;
use super::use_reading::Reading;

pub const PLOT_SURFACE: &str = "focus-visible:ring-ring/25 @container relative touch-pan-y rounded-md outline-none focus-visible:ring-[3px]";

#[component]
pub fn PlotFrame(
    #[props(into)] label: String,
    scale: Scale,
    height: f64,
    format_tick: Callback<f64, String>,
    axis_labels: Vec<AxisLabel>,
    #[props(default)] axis_align: LabelAlign,
    plot_width: PlotWidth,
    reading: Reading,
    #[props(default)] by_marks: bool,
    #[props(into)] plot_class: Option<String>,
    #[props(into)] value_axis_class: Option<String>,
    #[props(into)] class: Option<String>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        "grid grid-cols-[auto_minmax(0,1fr)] gap-x-2",
        &caller_classes,
    ]);
    let axis_caller_classes = value_axis_class.unwrap_or_default();
    let axis_classes = cn(&["col-start-1 row-start-1", &axis_caller_classes]);
    let plot_caller_classes = plot_class.unwrap_or_default();
    let plot_classes = cn(&[
        PLOT_SURFACE,
        "col-start-2 row-start-1",
        &plot_caller_classes,
    ]);
    let size = px_of(height);
    let point = move |event: PointerEvent| {
        if by_marks {
            return;
        }
        reading.point_at(event);
    };
    let click = move |event: MouseEvent| {
        if by_marks {
            return;
        }
        reading.click(event);
    };
    rsx! {
        div { class: "{classes}",
            ValueAxis {
                scale: scale.clone(),
                height,
                format: format_tick,
                class: axis_classes,
            }
            div {
                role: "group",
                tabindex: "0",
                "aria-label": "{label}",
                class: "{plot_classes}",
                style: "height:{size}",
                onresize: move |event| plot_width.measure(event),
                onmounted: move |event| reading.mount(event),
                onpointermove: point,
                onpointerdown: point,
                onpointerleave: move |event| reading.leave(event),
                onfocus: move |_| reading.focus(),
                onblur: move |_| reading.blur(),
                onkeydown: move |event| reading.press_key(event),
                onclick: click,
                GridLines { scale, height }
                {children}
            }
            div { class: "col-start-2 row-start-2 min-w-0",
                CategoryAxis { labels: axis_labels, align: axis_align, class: "mt-2" }
            }
        }
    }
}

#[component]
pub fn PathLayer(height: f64, #[props(into)] class: Option<String>, children: Element) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        "pointer-events-none absolute inset-0 size-full overflow-visible",
        &caller_classes,
    ]);
    let width = js_number(VIEW_WIDTH);
    let tall = js_number(height);
    rsx! {
        svg {
            "aria-hidden": "true",
            "viewBox": "0 0 {width} {tall}",
            "preserveAspectRatio": "none",
            class: "{classes}",
            {children}
        }
    }
}

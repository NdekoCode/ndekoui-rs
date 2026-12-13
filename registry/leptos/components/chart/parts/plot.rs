#![allow(dead_code, reason = "each chart uses only some of the plot pieces")]

use leptos::ev::{MouseEvent, PointerEvent};
use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::axis::{AxisLabel, CategoryAxis, GridLines, LabelAlign, TickFormat, ValueAxis};
use super::format::{js_number, px_of};
use super::path::VIEW_WIDTH;
use super::scale::Scale;
use super::use_plot_width::PlotWidth;
use super::use_reading::Reading;

/// A plot is a query container, so the readout and the marks inside it are placed in shares of its
/// width, and it lets the page scroll vertically under a finger while a sideways move reads values.
pub const PLOT_SURFACE: &str = "focus-visible:ring-ring/25 @container relative touch-pan-y rounded-md outline-none focus-visible:ring-[3px]";

/// A plot between its value axis on the left and its category axis underneath. Each part has its
/// own cell, so a plot whose value axis is hidden keeps its column. The plot is the one tab stop of
/// the chart and carries the handlers of `reading`.
#[component]
pub fn PlotFrame(
    /// The name of the plot and how to read it, for screen readers.
    #[prop(into)]
    label: Signal<String>,
    #[prop(into)] scale: Signal<Scale>,
    #[prop(into)] height: Signal<f64>,
    #[prop(into)] format_tick: Signal<TickFormat>,
    #[prop(into)] axis_labels: Signal<Vec<AxisLabel>>,
    #[prop(optional)] axis_align: LabelAlign,
    /// Measures the plot, for a chart that lays out by the room it has.
    plot_width: PlotWidth,
    reading: Reading,
    /// The marks are their own hit targets and call `reading.point_to`: the plot keeps only the
    /// leave, focus, blur and key handlers, as React's `markHandlers`.
    #[prop(optional)]
    by_marks: bool,
    #[prop(into, optional)] plot_class: Option<String>,
    #[prop(into, optional)] value_axis_class: Option<String>,
    #[prop(into, optional)] class: Option<String>,
    children: Children,
) -> impl IntoView {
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
    let style = move || {
        let size = px_of(height.get());
        format!("height:{size}")
    };
    let point = move |event: PointerEvent| {
        if by_marks {
            return;
        }
        reading.point_at(&event);
    };
    let click = move |event: MouseEvent| {
        if by_marks {
            return;
        }
        reading.click(&event);
    };
    view! {
        <div class=classes>
            <ValueAxis scale=scale height=height format=format_tick class=axis_classes />
            <div
                node_ref=plot_width.node()
                role="group"
                tabindex="0"
                aria-label=label
                class=plot_classes
                style=style
                on:pointermove=point
                on:pointerdown=point
                on:pointerleave=move |event| reading.leave(&event)
                on:focus=move |event| reading.focus(&event)
                on:blur=move |_| reading.blur()
                on:keydown=move |event| reading.press_key(&event)
                on:click=click
            >
                <GridLines scale=scale height=height />
                {children()}
            </div>
            <div class="col-start-2 row-start-2 min-w-0">
                <CategoryAxis labels=axis_labels align=axis_align class="mt-2" />
            </div>
        </div>
    }
}

/// The layer the paths are drawn in: `VIEW_WIDTH` units across whatever the width of the plot, and
/// real pixels down. Strokes keep their thickness because each path opts out of the stretch.
#[component]
pub fn PathLayer(
    #[prop(into)] height: Signal<f64>,
    #[prop(into, optional)] class: Option<String>,
    children: Children,
) -> impl IntoView {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        "pointer-events-none absolute inset-0 size-full overflow-visible",
        &caller_classes,
    ]);
    let view_box = move || {
        let width = js_number(VIEW_WIDTH);
        let tall = js_number(height.get());
        format!("0 0 {width} {tall}")
    };
    view! {
        <svg aria-hidden="true" viewBox=view_box preserveAspectRatio="none" class=classes>
            {children()}
        </svg>
    }
}

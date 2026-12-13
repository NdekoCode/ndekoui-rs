#![allow(dead_code, reason = "each chart uses only some of the readout pieces")]

use leptos::prelude::*;
use ndekoui_leptos::cn;

use super::format::js_number;

const GLIDE: &str = "transition-transform duration-200 ease-(--ease-out-strong)";

/// A mark on the crosshair travels with the reading, and appears in place when the reading opens.
const MARK_GLIDE: &str = "group-data-gliding/readout:transition-transform group-data-gliding/readout:duration-200 group-data-gliding/readout:ease-(--ease-out-strong)";

const BUBBLE: &str = "surface-raised flex max-w-[min(14rem,100cqw)] origin-bottom flex-col gap-1 rounded-lg px-2.5 py-1.5 text-xs";

const BUBBLE_FADE: &str = "transition-[opacity,scale] duration-[125ms] ease-(--ease-out-strong)";

fn glide_of(is_gliding: bool) -> &'static str {
    if is_gliding {
        return GLIDE;
    }
    ""
}

fn faded_unless(is_visible: bool) -> &'static str {
    if is_visible {
        return "";
    }
    "opacity-0"
}

fn hidden_bubble_of(is_visible: bool) -> &'static str {
    if is_visible {
        return "";
    }
    "scale-[0.97] opacity-0"
}

fn gliding_attribute_of(is_gliding: bool) -> Option<&'static str> {
    if is_gliding {
        return Some("true");
    }
    None
}

/// The one readout of a plot: a crosshair, the marks on it and a bubble. Every position is a share
/// of the plot's width, so nothing is measured. The bubble slides from its left edge to its right
/// edge as it crosses the plot, and stays mounted to fade out where it was.
#[component]
pub fn Readout(
    /// From 0 at the left edge of the plot to 1 at its right edge.
    #[prop(into)]
    ratio: Signal<f64>,
    /// Pixels from the top of the plot down to the point the bubble sits on.
    #[prop(into)]
    top: Signal<f64>,
    #[prop(into)] is_visible: Signal<bool>,
    /// True while the reading moves to another position: the bubble travels.
    #[prop(into)]
    is_gliding: Signal<bool>,
    #[prop(default = true)] has_crosshair: bool,
    /// What is drawn on the crosshair itself, such as the dot of each series.
    #[prop(into, optional)]
    marks: Option<ViewFn>,
    children: Children,
) -> impl IntoView {
    let glide = move || glide_of(is_gliding.get());
    let faded = move || faded_unless(is_visible.get());
    let share = move || {
        let share = ratio.get() * 100.0;
        js_number(share)
    };
    let column = move || {
        let share = share();
        format!("transform:translateX({share}cqw)")
    };
    let row = move || {
        let top = js_number(top.get());
        format!("transform:translateY({top}px)")
    };
    let slide = move || {
        let share = share();
        format!("transform:translateX(-{share}%)")
    };
    let column_classes = move || cn(&["absolute inset-y-0 left-0 w-0", glide()]);
    let crosshair_classes = move || {
        cn(&[
            "bg-foreground/15 absolute inset-y-0 left-0 w-px -translate-x-1/2 transition-opacity duration-150",
            faded(),
        ])
    };
    let marks_classes = move || {
        cn(&[
            "absolute inset-y-0 left-0 w-0 transition-opacity duration-150",
            faded(),
        ])
    };
    let row_classes = move || cn(&["absolute top-0 left-0 size-0", glide()]);
    let slide_classes = move || cn(&["absolute bottom-2.5 left-0 w-max", glide()]);
    let bubble_classes = move || cn(&[BUBBLE, BUBBLE_FADE, hidden_bubble_of(is_visible.get())]);
    let crosshair = has_crosshair.then(|| view! { <span class=crosshair_classes></span> });
    let drawn_marks = marks.map(|marks| marks.run());
    view! {
        <div
            aria-hidden="true"
            data-gliding=move || gliding_attribute_of(is_gliding.get())
            class="group/readout pointer-events-none absolute inset-0 z-10"
        >
            <div class=column_classes style=column>
                {crosshair}
                <div class=marks_classes>{drawn_marks}</div>
                <div class=row_classes style=row>
                    <div class=slide_classes style=slide>
                        <div class=bubble_classes>{children()}</div>
                    </div>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn ReadoutTitle(children: Children) -> impl IntoView {
    view! { <span class="text-muted-foreground">{children()}</span> }
}

/// One figure of the readout, with the colour of its series drawn as a short stroke. Text never
/// wears it.
#[component]
pub fn ReadoutRow(
    #[prop(into)] value: Signal<String>,
    #[prop(into)] name: Signal<String>,
    #[prop(into, optional)] color: MaybeProp<String>,
) -> impl IntoView {
    let stroke = move || {
        let color = color.get()?;
        let stroke = view! {
            <span
                class="h-0.5 w-2.5 shrink-0 rounded-full"
                style=format!("background-color:{color}")
            ></span>
        };
        Some(stroke)
    };
    view! {
        <span class="flex items-center gap-2">
            {stroke}
            <span class="text-[13px] font-medium tabular-nums">{value}</span>
            <span class="text-muted-foreground min-w-0 truncate">{name}</span>
        </span>
    }
}

/// The mark of one series where the crosshair meets it, ringed in the colour of the surface.
#[component]
pub fn ReadoutDot(
    #[prop(into)] top: Signal<f64>,
    #[prop(into)] color: Signal<String>,
) -> impl IntoView {
    let classes = cn(&[
        "ring-card absolute -top-1 left-0 size-2 rounded-full ring-2",
        MARK_GLIDE,
    ]);
    let style = move || {
        let top = js_number(top.get());
        let color = color.get();
        format!("background-color:{color};transform:translate(-50%, {top}px)")
    };
    view! { <span class=classes style=style></span> }
}

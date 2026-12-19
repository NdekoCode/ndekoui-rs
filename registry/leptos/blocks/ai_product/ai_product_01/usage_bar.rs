use leptos::html::Span;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_leptos::progress::number_text;
use ndekoui_leptos::use_prefers_reduced_motion;

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::series_color_of;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{ByModel, MODELS, Model, PeriodId, share_of};

const STAGGER_S: f64 = 0.07;

const FILL_S: f64 = 0.7;

/// motion's `EASE_OUT_STRONG`, as the browser writes it.
const EASING: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

#[derive(Clone, Copy, PartialEq)]
struct Layer {
    color: &'static str,
    share: f64,
    delay: f64,
}

/// The segments overlap, longest at the bottom: each layer reaches the end
/// of its model, so the one on top is the first segment.
fn layers_of(by_model: &ByModel, limit: u32) -> Vec<Layer> {
    let mut layers = Vec::new();
    let mut running = 0_u32;
    for (index, model) in MODELS.iter().enumerate() {
        running += by_model[index];
        let layer = Layer {
            color: series_color_of(model.series),
            share: share_of(f64::from(running), f64::from(limit)),
            delay: index as f64 * STAGGER_S,
        };
        layers.push(layer);
    }
    layers.reverse();
    layers
}

/// Segments refill only after a change, and never under reduced motion.
fn grows_of(has_changed: bool, should_reduce_motion: bool) -> bool {
    if should_reduce_motion {
        return false;
    }
    has_changed
}

fn credits_text(value: u32) -> String {
    let options = NumberFormatOptions::new();
    let format = NumberFormat::new(NumberLocale::EnUs, &options);
    let Ok(format) = format else {
        return value.to_string();
    };
    format.format(f64::from(value))
}

/// The transform motion writes for a scale along one axis: none at full
/// size.
pub fn scale_transform_of(function: &str, share: f64) -> String {
    if share == 1.0 {
        return "none".to_string();
    }
    let share_text = number_text(share);
    format!("{function}({share_text})")
}

/// Plays an element's transform from `start` to the `end` it is drawn
/// with, once, as motion's `initial` does for an element that mounts. The
/// element holds `start` through its delay. Nothing plays where the browser
/// has no animations.
pub fn grow_from(element: &Element, start: &str, end: &str, delay_s: f64, duration_s: f64) {
    let keyframes = format!(r#"[{{"transform":"{start}"}},{{"transform":"{end}"}}]"#);
    let delay_ms = delay_s * 1000.0;
    let duration_ms = duration_s * 1000.0;
    let options = format!(
        r#"{{"duration":{duration_ms},"delay":{delay_ms},"easing":"{EASING}","fill":"backwards"}}"#
    );
    let Ok(keyframes) = JSON::parse(&keyframes) else {
        return;
    };
    let Ok(options) = JSON::parse(&options) else {
        return;
    };
    let Ok(animate) = Reflect::get(element, &JsValue::from_str("animate")) else {
        return;
    };
    let Ok(animate) = animate.dyn_into::<Function>() else {
        return;
    };
    let _ = animate.call2(element, &keyframes, &options);
}

/// One model's segment, drawn at its share, which grows from nothing when
/// it mounts after a change.
#[component]
fn LayerFill(layer: Layer, grows: bool) -> impl IntoView {
    let node = NodeRef::<Span>::new();
    let drawn = scale_transform_of("scaleX", layer.share);
    let style = format!("background-color:{};transform:{drawn}", layer.color);
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(element) = node.get() else {
            return;
        };
        if grows {
            grow_from(&element, "scaleX(0)", &drawn, layer.delay, FILL_S);
        }
    });
    view! { <span node_ref=node style=style class="absolute inset-0 origin-left"></span> }
}

/// The credits used against the limit, as one bar of overlapping model
/// segments, with the limit marked at its end.
#[component]
pub fn UsageBar(
    #[prop(into)] period_id: Signal<PeriodId>,
    #[prop(into)] limit: Signal<u32>,
    #[prop(into)] used: Signal<u32>,
    #[prop(into)] by_model: Signal<ByModel>,
    #[prop(into)] has_changed: Signal<bool>,
) -> impl IntoView {
    let should_reduce_motion = use_prefers_reduced_motion();
    let label = move || {
        let used_text = credits_text(used.get());
        let limit_text = credits_text(limit.get());
        format!("{used_text} of {limit_text} credits used")
    };
    let limit_value = Signal::derive(move || f64::from(limit.get()));
    // Each period draws its own layers, as React keys them by period, and
    // reads once whether they grow.
    let layers = move || {
        period_id.track();
        let changed = has_changed.get_untracked();
        let reduced = should_reduce_motion.get_untracked();
        let grows = grows_of(changed, reduced);
        let figures = by_model.get_untracked();
        let shown = layers_of(&figures, limit.get_untracked());
        let fills = shown
            .into_iter()
            .map(move |layer| view! { <LayerFill layer=layer grows=grows /> });
        fills.collect_view()
    };
    view! {
        <div class="relative flex flex-col gap-1.5">
            <p class="text-muted-foreground flex items-baseline justify-end gap-1 text-xs">
                "Limit"
                <MotionNumber value=limit_value class="text-foreground" />
            </p>
            <div class="relative">
                <div
                    role="img"
                    aria-label=label
                    class="bg-foreground/[0.06] relative h-3 overflow-hidden rounded-full"
                >
                    {layers}
                </div>
                <span
                    aria-hidden="true"
                    class="bg-foreground/40 absolute end-0 -top-1 -bottom-1 w-px"
                ></span>
            </div>
        </div>
    }
}

/// Each model with its colour, its mark and the credits it used.
#[component]
pub fn ModelLegend(#[prop(into)] by_model: Signal<ByModel>) -> impl IntoView {
    let row_of = move |(index, model): (usize, &Model)| {
        let model = *model;
        let color = series_color_of(model.series);
        let dot_style = format!("background-color:{color}");
        let figure = Signal::derive(move || {
            let figures = by_model.get();
            f64::from(figures[index])
        });
        view! {
            <li class="flex min-w-0 items-center gap-2">
                <span aria-hidden="true" style=dot_style class="size-2 shrink-0 rounded-full"></span>
                <BrandTile brand=model.brand size=BrandTileSize::Sm />
                <span class="min-w-0 flex-1 truncate text-[13px]">{model.name}</span>
                <MotionNumber value=figure class="text-muted-foreground text-xs" />
            </li>
        }
    };
    let rows = move || {
        let numbered = MODELS.iter().enumerate();
        let rows = numbered.map(row_of);
        rows.collect_view()
    };
    view! { <ul class="grid grid-cols-2 gap-x-4 gap-y-2 @xl:grid-cols-4">{rows}</ul> }
}

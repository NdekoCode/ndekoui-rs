use dioxus::prelude::*;
use ndekoui_dioxus::number_format::{NumberFormat, NumberFormatOptions, NumberLocale};
use ndekoui_dioxus::progress::number_text;
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::core::motion_number::MotionNumber;
use crate::components::lib::agent_run::{SeriesSlot, series_color_of};
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};

use super::data::{ByModel, MODELS, PeriodId, share_of};

const STAGGER_S: f64 = 0.07;

const FILL_S: f64 = 0.7;

/// motion's `EASE_OUT_STRONG`, as the browser writes it.
const EASING: &str = "cubic-bezier(0.23, 1, 0.32, 1)";

/// Where the script takes the mark of the element it plays.
const MARK_SLOT: &str = "__MARK__";

/// Where the script takes its keyframes.
const KEYFRAMES_SLOT: &str = "__KEYFRAMES__";

/// Where the script takes its timing.
const OPTIONS_SLOT: &str = "__OPTIONS__";

/// Plays the keyframes on the marked element, once, where the browser has
/// animations.
const GROW: &str = r#"
const element = document.querySelector(`[data-ndekoui-grow="__MARK__"]`);
element?.animate?.(__KEYFRAMES__, __OPTIONS__);
"#;

#[derive(Clone, Copy, PartialEq)]
struct Layer {
    name: &'static str,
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
            name: model.name,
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

/// The mark the grow script finds an element by: only on an element that
/// grows, so the server render stays React's.
pub fn grow_mark_of(grows: bool, id: &str) -> Option<String> {
    if !grows {
        return None;
    }
    Some(id.to_string())
}

/// Plays the transform of the element marked `mark` from `start` to the
/// `end` it is drawn with, once, as motion's `initial` does for an element
/// that mounts. The element holds `start` through its delay. Call it from
/// the element's `onmounted`. Nothing runs on the server.
pub fn grow_from(mark: &str, start: &str, end: &str, delay_s: f64, duration_s: f64) {
    let keyframes = format!(r#"[{{"transform":"{start}"}},{{"transform":"{end}"}}]"#);
    let delay_ms = delay_s * 1000.0;
    let duration_ms = duration_s * 1000.0;
    let options = format!(
        r#"{{"duration":{duration_ms},"delay":{delay_ms},"easing":"{EASING}","fill":"backwards"}}"#
    );
    let with_mark = GROW.replace(MARK_SLOT, mark);
    let with_keyframes = with_mark.replace(KEYFRAMES_SLOT, &keyframes);
    let script = with_keyframes.replace(OPTIONS_SLOT, &options);
    // The script needs no answer: it runs on its own.
    let _ = document::eval(&script);
}

/// One model's segment, drawn at its share, which grows from nothing when
/// it mounts after a change.
#[component]
fn LayerFill(layer: Layer, grows: bool) -> Element {
    let grows = use_hook(|| grows);
    let id = use_id();
    let drawn = scale_transform_of("scaleX", layer.share);
    let style = format!("background-color:{};transform:{drawn}", layer.color);
    let mark = grow_mark_of(grows, &id);
    let start_growing = move |_| {
        if grows {
            grow_from(&id, "scaleX(0)", &drawn, layer.delay, FILL_S);
        }
    };
    rsx! {
        span {
            "data-ndekoui-grow": mark,
            onmounted: start_growing,
            style,
            class: "absolute inset-0 origin-left",
        }
    }
}

/// The credits used against the limit, as one bar of overlapping model
/// segments, with the limit marked at its end.
#[component]
pub fn UsageBar(
    period_id: PeriodId,
    limit: u32,
    used: u32,
    by_model: ByModel,
    has_changed: bool,
) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let layers = layers_of(&by_model, limit);
    let grows = grows_of(has_changed, should_reduce_motion());
    let used_text = credits_text(used);
    let limit_text = credits_text(limit);
    let label = format!("{used_text} of {limit_text} credits used");
    let period_key = period_id.key();
    rsx! {
        div { class: "relative flex flex-col gap-1.5",
            p { class: "text-muted-foreground flex items-baseline justify-end gap-1 text-xs",
                "Limit"
                MotionNumber { value: f64::from(limit), class: "text-foreground" }
            }
            div { class: "relative",
                div {
                    role: "img",
                    aria_label: label,
                    class: "bg-foreground/[0.06] relative h-3 overflow-hidden rounded-full",
                    for layer in layers {
                        LayerFill {
                            key: "{period_key}-{layer.name}",
                            layer,
                            grows,
                        }
                    }
                }
                span {
                    "aria-hidden": "true",
                    class: "bg-foreground/40 absolute end-0 -top-1 -bottom-1 w-px",
                }
            }
        }
    }
}

fn dot_style_of(series: SeriesSlot) -> String {
    let color = series_color_of(series);
    format!("background-color:{color}")
}

/// Each model with its colour, its mark and the credits it used.
#[component]
pub fn ModelLegend(by_model: ByModel) -> Element {
    rsx! {
        ul { class: "grid grid-cols-2 gap-x-4 gap-y-2 @xl:grid-cols-4",
            for (index, model) in MODELS.into_iter().enumerate() {
                li {
                    key: "{model.name}",
                    class: "flex min-w-0 items-center gap-2",
                    span {
                        "aria-hidden": "true",
                        style: dot_style_of(model.series),
                        class: "size-2 shrink-0 rounded-full",
                    }
                    BrandTile { brand: model.brand, size: BrandTileSize::Sm }
                    span { class: "min-w-0 flex-1 truncate text-[13px]", "{model.name}" }
                    MotionNumber {
                        value: f64::from(by_model[index]),
                        class: "text-muted-foreground text-xs",
                    }
                }
            }
        }
    }
}

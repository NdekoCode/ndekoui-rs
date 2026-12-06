use dioxus::prelude::*;
use ndekoui_dioxus::Orientation;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::number_format::NumberFormatOptions;
use ndekoui_dioxus::slider::{
    Slider as SliderPrimitive, SliderChangeReason, SliderControl, SliderIndicator, SliderThumb,
    SliderTrack, ThumbCollision,
};

const ROOT: &str = "data-[orientation=horizontal]:w-full data-[orientation=vertical]:h-full";

const CONTROL: &str = "relative flex touch-none items-center select-none data-disabled:opacity-50 data-[orientation=horizontal]:w-full data-[orientation=horizontal]:py-2 data-[orientation=vertical]:h-full data-[orientation=vertical]:min-h-40 data-[orientation=vertical]:flex-col data-[orientation=vertical]:px-2";

const TRACK: &str = "bg-foreground/10 relative grow rounded-full data-[orientation=horizontal]:h-1 data-[orientation=horizontal]:w-full data-[orientation=vertical]:h-full data-[orientation=vertical]:w-1";

const INDICATOR: &str = "bg-primary rounded-full";

const THUMB: &str = "block size-4 shrink-0 rounded-full bg-white shadow-[0_1px_3px_rgb(0_0_0/0.18)] hairline-ring ring-foreground/15 outline-none transition-[scale,box-shadow] duration-150 ease-(--ease-out-strong) has-focus-visible:ring-[3px] has-focus-visible:ring-ring/30 data-dragging:scale-110 data-disabled:pointer-events-none";

const THUMB_VALUE: &str = "pointer-events-none absolute bottom-full left-1/2 mb-2 -translate-x-1/2 rounded-md bg-foreground px-1.5 py-0.5 text-xs font-medium whitespace-nowrap text-background tabular-nums origin-bottom scale-95 opacity-0 transition-[opacity,scale] duration-150 ease-(--ease-out-strong) group-data-dragging/thumb:scale-100 group-data-dragging/thumb:opacity-100 group-has-focus-visible/thumb:scale-100 group-has-focus-visible/thumb:opacity-100";

/// A value bubble above the thumb, shown while it is dragged or focused
/// from the keyboard. Its other attributes reach the `<span>` through
/// `attributes`.
#[component]
pub fn SliderThumbValue(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[THUMB_VALUE, &caller_classes]);

    rsx! {
        span {
            "data-slot": "slider-thumb-value",
            aria_hidden: "true",
            class: classes,
            ..attributes,
            {children}
        }
    }
}

/// A track with one thumb per value: `vec![40.0]` draws one thumb,
/// `vec![8.0, 24.0]` a range. `thumb_labels` names each thumb,
/// `thumb_content` draws inside each thumb (a `SliderThumbValue`, say), and
/// `get_aria_value_text` writes what each thumb announces from the
/// formatted value, the value and the index. Its other attributes reach the
/// root `<div>` through `attributes`.
#[component]
pub fn Slider(
    #[props(into)] class: Option<String>,
    value: Option<Vec<f64>>,
    default_value: Option<Vec<f64>>,
    #[props(default = 0.0)] min: f64,
    #[props(default = 100.0)] max: f64,
    #[props(default = 1.0)] step: f64,
    #[props(default = 10.0)] large_step: f64,
    #[props(default)] min_steps_between_values: f64,
    #[props(default)] orientation: Orientation,
    #[props(default)] disabled: bool,
    #[props(into)] name: Option<String>,
    #[props(default)] thumb_collision: ThumbCollision,
    on_value_change: Option<EventHandler<Vec<f64>>>,
    on_value_change_details: Option<EventHandler<(Vec<f64>, SliderChangeReason)>>,
    on_value_committed: Option<EventHandler<Vec<f64>>>,
    #[props(default)] thumb_labels: Vec<String>,
    #[props(into)] thumb_class: Option<String>,
    thumb_content: Option<Callback<usize, Element>>,
    get_aria_value_text: Option<Callback<(String, f64, usize), String>>,
    /// How the thumbs announce their values, as `15 GB`.
    format: Option<NumberFormatOptions>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let thumb_count = thumb_count_of(value.clone(), default_value.clone());
    let caller_classes = class.unwrap_or_default();
    let root_classes = cn(&[ROOT, &caller_classes]);
    let caller_thumb_classes = thumb_class.unwrap_or_default();
    let thumb_classes = cn(&[THUMB, "group/thumb relative", &caller_thumb_classes]);

    rsx! {
        SliderPrimitive {
            class: root_classes,
            value,
            default_value,
            min,
            max,
            step,
            large_step,
            min_steps_between_values,
            orientation,
            disabled,
            name,
            thumb_collision,
            on_value_change,
            on_value_change_details,
            on_value_committed,
            format,
            attributes,
            "data-slot": "slider",
            SliderControl { class: CONTROL,
                SliderTrack { class: TRACK,
                    SliderIndicator { class: INDICATOR }
                    for index in 0..thumb_count {
                        SliderThumb {
                            key: "{index}",
                            index,
                            aria_label: thumb_labels.get(index).cloned(),
                            value_text: get_aria_value_text,
                            class: thumb_classes.clone(),
                            {thumb_content.map(|draw| draw.call(index))}
                        }
                    }
                }
            }
        }
    }
}

/// How many thumbs the values draw: one per value, one at least.
fn thumb_count_of(value: Option<Vec<f64>>, default_value: Option<Vec<f64>>) -> usize {
    let values = value.or(default_value);
    let count = values.map_or(1, |values| values.len());
    count.max(1)
}

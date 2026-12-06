use leptos::prelude::*;
use ndekoui_leptos::Orientation;
use ndekoui_leptos::cn;
use ndekoui_leptos::number_format::NumberFormatOptions;
use ndekoui_leptos::slider::{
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
/// `attr:`.
#[component]
pub fn SliderThumbValue(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[THUMB_VALUE, &caller_classes])
    };

    view! {
        <span data-slot="slider-thumb-value" aria-hidden="true" class=classes>
            {children.map(|children| children())}
        </span>
    }
}

/// A track with one thumb per value: `vec![40.0]` draws one thumb,
/// `vec![8.0, 24.0]` a range. `thumb_labels` names each thumb,
/// `thumb_content` draws inside each thumb (a `SliderThumbValue`, say), and
/// `get_aria_value_text` writes what each thumb announces from the
/// formatted value, the value and the index. Its other attributes reach the
/// root `<div>` through `attr:`.
#[component]
pub fn Slider(
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] value: MaybeProp<Vec<f64>>,
    #[prop(into, optional)] default_value: MaybeProp<Vec<f64>>,
    #[prop(into, default = Signal::stored(0.0))] min: Signal<f64>,
    #[prop(into, default = Signal::stored(100.0))] max: Signal<f64>,
    #[prop(into, default = Signal::stored(1.0))] step: Signal<f64>,
    #[prop(into, default = Signal::stored(10.0))] large_step: Signal<f64>,
    #[prop(into, optional)] min_steps_between_values: Signal<f64>,
    #[prop(into, optional)] orientation: Signal<Orientation>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] name: MaybeProp<String>,
    #[prop(into, optional)] thumb_collision: Signal<ThumbCollision>,
    #[prop(into, optional)] on_value_change: Option<Callback<Vec<f64>>>,
    #[prop(into, optional)] on_value_change_details: Option<
        Callback<(Vec<f64>, SliderChangeReason)>,
    >,
    #[prop(into, optional)] on_value_committed: Option<Callback<Vec<f64>>>,
    #[prop(into, optional)] thumb_labels: Vec<String>,
    #[prop(into, optional)] thumb_class: MaybeProp<String>,
    #[prop(into, optional)] thumb_content: Option<Callback<usize, AnyView>>,
    #[prop(into, optional)] get_aria_value_text: Option<Callback<(String, f64, usize), String>>,
    /// How the thumbs announce their values, as `15 GB`.
    #[prop(optional)]
    format: Option<NumberFormatOptions>,
) -> impl IntoView {
    let thumb_count = thumb_count_of(value.get_untracked(), default_value.get_untracked());
    let root_classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[ROOT, &caller_classes])
    });
    let thumb_classes = Signal::derive(move || {
        let caller_class = thumb_class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[THUMB, "group/thumb relative", &caller_classes])
    });
    // Drawn inside the slider, which gives the thumbs their context.
    let draw_thumb = move |index: usize| {
        let label = thumb_labels.get(index).cloned();
        let content = thumb_content.map(|draw| draw.run(index));
        view! {
            <SliderThumb
                index=index
                aria_label=label
                nostrip:value_text=get_aria_value_text
                class=thumb_classes
            >
                {content}
            </SliderThumb>
        }
    };

    view! {
        <SliderPrimitive
            class=root_classes
            value=value
            default_value=default_value
            min=min
            max=max
            step=step
            large_step=large_step
            min_steps_between_values=min_steps_between_values
            orientation=orientation
            disabled=disabled
            name=name
            thumb_collision=thumb_collision
            nostrip:on_value_change=on_value_change
            nostrip:on_value_change_details=on_value_change_details
            nostrip:on_value_committed=on_value_committed
            nostrip:format=format
            attr:data-slot="slider"
        >
            <SliderControl class=CONTROL>
                <SliderTrack class=TRACK>
                    <SliderIndicator class=INDICATOR />
                    {(0..thumb_count).map(draw_thumb).collect_view()}
                </SliderTrack>
            </SliderControl>
        </SliderPrimitive>
    }
}

/// How many thumbs the values draw: one per value, one at least.
fn thumb_count_of(value: Option<Vec<f64>>, default_value: Option<Vec<f64>>) -> usize {
    let values = value.or(default_value);
    let count = values.map_or(1, |values| values.len());
    count.max(1)
}

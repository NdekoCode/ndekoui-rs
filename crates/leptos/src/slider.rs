//! The headless slider: Base UI's `Slider.Root`, `Slider.Control`,
//! `Slider.Track`, `Slider.Indicator` and `Slider.Thumb`, for Leptos.
//!
//! ```ignore
//! use ndekoui_leptos::slider::{
//!     Slider, SliderControl, SliderIndicator, SliderThumb, SliderTrack,
//! };
//!
//! view! {
//!     <Slider default_value=vec![8.0, 24.0] max=40.0>
//!         <SliderControl>
//!             <SliderTrack>
//!                 <SliderIndicator />
//!                 <SliderThumb index=0 aria_label="Shortest estimate" />
//!                 <SliderThumb index=1 aria_label="Longest estimate" />
//!             </SliderTrack>
//!         </SliderControl>
//!     </Slider>
//! }
//! ```
//!
//! Each thumb holds a hidden `<input type="range">` that takes the focus
//! and the keys: the arrows move by the step, Shift and the page keys by the
//! large step, Home and End to the bounds or the neighbours. A press on the
//! control moves the closest thumb under the pointer and drags it.

use std::collections::BTreeMap;

use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use ndekoui_core::Orientation;
use ndekoui_core::number_format::NumberFormatOptions;
use ndekoui_core::slider::{
    CollisionInput, ControlGeometry, INTENTIONAL_DRAG_COUNT, KeyPress, SliderKey, SliderRange,
    formatted_number, formatted_value_text, indicator_style, keeps_min_distance, key_value,
    pointer_value, pressed_thumb, resolve_thumb_collision, shown_values, slider_value, thumb_style,
    thumb_z_index, value_to_percent,
};
use web_sys::{Element, EventTarget, FocusOptions, HtmlElement, HtmlInputElement, PointerEvent};

pub use ndekoui_core::slider::{SliderChangeReason, ThumbCollision};

use crate::id::use_id;
use crate::listener::{BUBBLE, Listener};

const PRESENT: &str = "";
const PRIMARY_BUTTON: i16 = 0;

/// Base UI's `visuallyHidden`, stretched over the thumb so a screen reader's
/// focus ring matches the thumb.
const THUMB_INPUT_STYLE: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:100%;height:100%;margin:0;position:fixed;top:0;left:0";

/// What the parts of a slider share.
#[derive(Clone, Copy)]
struct SliderContext {
    values: Signal<Vec<f64>>,
    range: Signal<SliderRange>,
    orientation: Signal<Orientation>,
    disabled: Signal<bool>,
    name: Signal<Option<String>>,
    collision: Signal<ThumbCollision>,
    dragging: RwSignal<bool>,
    active: RwSignal<Option<usize>>,
    last_used: RwSignal<Option<usize>>,
    thumbs: StoredValue<BTreeMap<usize, NodeRef<html::Div>>>,
    /// The thumb a pointer pressed, or the closest one to a press on the
    /// control: Base UI's `pressedThumbIndexRef`.
    pressed_index: StoredValue<Option<usize>>,
    /// How far from the pressed thumb's centre the pointer went down.
    pressed_offset: StoredValue<Option<f64>>,
    change: Callback<(Vec<f64>, usize, SliderChangeReason), bool>,
    commit: Callback<Vec<f64>>,
    /// How the thumbs write their values for assistive technology.
    format: Option<NumberFormatOptions>,
}

impl SliderContext {
    fn is_vertical(&self) -> bool {
        let orientation = self.orientation.get_untracked();
        orientation == Orientation::Vertical
    }

    /// Base UI's `handleInputChange`: the thumb at `index` takes `input`,
    /// from a key or the input itself, and the change is committed at once.
    fn input_change(&self, input: f64, index: usize, reason: SliderChangeReason) {
        let values = self.values.get_untracked();
        let range = self.range.get_untracked();
        let next = slider_value(input, index, &values, &range);
        let keeps_distance = keeps_min_distance(&next, &range);
        if !keeps_distance {
            return;
        }
        let applied = self.change.run((next.clone(), index, reason));
        if applied {
            self.commit.run(next);
        }
    }

    fn thumb_element(&self, index: usize) -> Option<web_sys::HtmlDivElement> {
        let node = self
            .thumbs
            .with_value(|thumbs| thumbs.get(&index).copied())?;
        node.get_untracked()
    }

    fn thumb_input(&self, index: usize) -> Option<HtmlInputElement> {
        let thumb = self.thumb_element(index)?;
        thumb_input_of(&thumb)
    }

    fn focus_thumb(&self, index: usize) {
        let Some(input) = self.thumb_input(index) else {
            return;
        };
        let options = FocusOptions::new();
        options.set_prevent_scroll(true);
        set_focus_visible(&options, false);
        let _ = input.focus_with_options(&options);
    }
}

/// Base UI's `Slider.Root`: a `<div role="group">` holding one value per
/// thumb. A single thumb takes `vec![40.0]`, a range one value per thumb.
///
/// `value` makes the slider show the caller's values, and `default_value`
/// gives the values it starts with. Other attributes and events reach the
/// `<div>` through `attr:` and `on:`.
#[component]
pub fn Slider(
    /// The values, held by the caller.
    #[prop(into, optional)]
    value: MaybeProp<Vec<f64>>,
    /// The values the slider starts with, when the caller does not hold
    /// them. The minimum when left out.
    #[prop(into, optional)]
    default_value: MaybeProp<Vec<f64>>,
    /// The smallest value, 0 by default.
    #[prop(into, default = Signal::stored(0.0))]
    min: Signal<f64>,
    /// The largest value, 100 by default.
    #[prop(into, default = Signal::stored(100.0))]
    max: Signal<f64>,
    /// The step every value lands on, 1 by default.
    #[prop(into, default = Signal::stored(1.0))]
    step: Signal<f64>,
    /// The step of Page Up, Page Down and the arrows with Shift, 10 by
    /// default.
    #[prop(into, default = Signal::stored(10.0))]
    large_step: Signal<f64>,
    /// How many steps two thumbs of a range keep between them.
    #[prop(into, optional)]
    min_steps_between_values: Signal<f64>,
    /// Which way the slider runs.
    #[prop(into, optional)]
    orientation: Signal<Orientation>,
    /// Whether the slider ignores the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// The name of the thumbs' inputs, for a form.
    #[prop(into, optional)]
    name: MaybeProp<String>,
    /// What happens when a dragged thumb reaches its neighbour.
    #[prop(into, optional)]
    thumb_collision: Signal<ThumbCollision>,
    /// Runs with the new values each time the user moves a thumb.
    #[prop(into, optional)]
    on_value_change: Option<Callback<Vec<f64>>>,
    /// Runs with the new values and why they changed, as the details of
    /// Base UI's `onValueChange`.
    #[prop(into, optional)]
    on_value_change_details: Option<Callback<(Vec<f64>, SliderChangeReason)>>,
    /// Runs with the values once the user lets go of a thumb or a key
    /// moved one.
    #[prop(into, optional)]
    on_value_committed: Option<Callback<Vec<f64>>>,
    /// The classes of the `<div>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// How the thumbs write their values in `aria-valuetext`, as Base UI's
    /// `format`.
    #[prop(optional)]
    format: Option<NumberFormatOptions>,
    /// The control, with the track and the thumbs inside.
    children: Children,
) -> impl IntoView {
    let range = Signal::derive(move || SliderRange {
        min: min.get(),
        max: max.get(),
        step: step.get(),
        large_step: large_step.get(),
        min_steps_between_values: min_steps_between_values.get(),
    });
    let starting = default_value.get_untracked();
    let starting_values = starting.unwrap_or_else(|| vec![min.get_untracked()]);
    let held = RwSignal::new(starting_values);
    let values = Signal::derive(move || {
        let caller = value.get();
        let raw = caller.unwrap_or_else(|| held.get());
        let bounds = range.get();
        shown_values(&raw, &bounds)
    });
    let change = Callback::new(
        move |(next, _index, reason): (Vec<f64>, usize, SliderChangeReason)| {
            let current = values.get_untracked();
            let is_same = next == current;
            let is_invalid = next.iter().any(|value| value.is_nan());
            let ignored = is_same || is_invalid;
            if ignored {
                return false;
            }
            if let Some(handler) = on_value_change {
                handler.run(next.clone());
            }
            if let Some(handler) = on_value_change_details {
                handler.run((next.clone(), reason));
            }
            held.set(next);
            true
        },
    );
    let commit = Callback::new(move |committed: Vec<f64>| {
        if let Some(handler) = on_value_committed {
            handler.run(committed);
        }
    });
    let name_signal = Signal::derive(move || name.get());
    let dragging = RwSignal::new(false);
    let active = RwSignal::new(None);
    let context = SliderContext {
        values,
        range,
        orientation,
        disabled,
        name: name_signal,
        collision: thumb_collision,
        dragging,
        active,
        last_used: RwSignal::new(None),
        thumbs: StoredValue::new(BTreeMap::new()),
        pressed_index: StoredValue::new(None),
        pressed_offset: StoredValue::new(None),
        change,
        commit,
        format,
    };
    let root_node = NodeRef::<html::Div>::new();
    blur_when_disabled(context, root_node);
    let id = use_id();

    view! {
        <div
            node_ref=root_node
            data-orientation=move || orientation.get().as_str()
            data-disabled=move || present_when(disabled.get())
            data-dragging=move || present_when(dragging.get())
            id=id
            role="group"
            class=move || class.get()
        >
            <Provider value=context>{children()}</Provider>
        </div>
    }
}

/// Takes the focus out of a slider that becomes disabled, as Base UI does
/// for Firefox and Safari, which keep it on a disabled input.
fn blur_when_disabled(context: SliderContext, root_node: NodeRef<html::Div>) {
    Effect::new(move || {
        let is_disabled = context.disabled.get();
        if !is_disabled {
            return;
        }
        let Some(root) = root_node.get_untracked() else {
            return;
        };
        let focused = document().active_element();
        let Some(focused) = focused else {
            return;
        };
        let holds_focus = root.contains(Some(&focused));
        if holds_focus {
            blur(&focused);
        }
        context.active.set(None);
    });
}

fn blur(element: &Element) {
    let Some(html_element) = element.dyn_ref::<HtmlElement>() else {
        return;
    };
    let _ = html_element.blur();
}

/// What a press on the control follows while the pointer is down.
#[derive(Default)]
struct Press {
    /// How many times the pointer moved since it went down.
    move_count: u32,
    /// The values when the press started, for a range.
    initial: Option<Vec<f64>>,
    /// The values the last move gave.
    current: Option<Vec<f64>>,
    /// The document listeners, removed once the press ends.
    listeners: Vec<Listener>,
}

/// Base UI's `Slider.Control`: the `<div>` a pointer presses to move the
/// closest thumb and drag it.
#[component]
pub fn SliderControl(
    /// The classes of the `<div>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The track.
    children: Children,
) -> impl IntoView {
    let context = expect_context::<SliderContext>();
    let control_node = NodeRef::<html::Div>::new();
    let press = StoredValue::new_local(Press::default());

    let pointer_down = move |event: ev::PointerEvent| {
        on_control_pointer_down(context, control_node, press, &event);
    };
    on_cleanup(move || {
        press.update_value(|state| state.listeners.clear());
    });

    view! {
        <div
            node_ref=control_node
            data-orientation=move || context.orientation.get().as_str()
            data-disabled=move || present_when(context.disabled.get())
            data-dragging=move || present_when(context.dragging.get())
            class=move || class.get()
            on:pointerdown=pointer_down
        >
            {children()}
        </div>
    }
}

type PressValue = StoredValue<Press, LocalStorage>;

fn on_control_pointer_down(
    context: SliderContext,
    control_node: NodeRef<html::Div>,
    press: PressValue,
    event: &PointerEvent,
) {
    let Some(control) = control_node.get_untracked() else {
        return;
    };
    let is_disabled = context.disabled.get_untracked();
    let is_primary = event.button() == PRIMARY_BUTTON;
    let was_handled = event.default_prevented();
    let ignored = is_disabled || !is_primary || was_handled;
    if ignored {
        return;
    }
    let target = event.target();
    let on_disabled_thumb = is_disabled_thumb(context, target.as_ref());
    if on_disabled_thumb {
        context.pressed_index.set_value(None);
        context.pressed_offset.set_value(None);
        return;
    }
    let x = f64::from(event.client_x());
    let y = f64::from(event.client_y());
    start_pressing(context, press, x, y);
    let Some(finger) = finger_state(context, &control, press, x, y) else {
        return;
    };
    let focused_thumb = thumb_holds_focus(context, finger.thumb_index);
    if focused_thumb {
        event.prevent_default();
    } else {
        let thumb_index = finger.thumb_index;
        request_animation_frame(move || context.focus_thumb(thumb_index));
    }
    context.dragging.set(true);
    let pressed_on_thumb = context.pressed_offset.get_value().is_some();
    if !pressed_on_thumb {
        set_value_from_pointer(context, press, finger, SliderChangeReason::TrackPress);
    }
    let pointer_id = event.pointer_id();
    let _ = control.set_pointer_capture(pointer_id);
    press.update_value(|state| state.move_count = 0);
    listen_to_document(context, control, press);
}

fn listen_to_document(context: SliderContext, control: web_sys::HtmlDivElement, press: PressValue) {
    let target: EventTarget = document().into();
    let move_control = control.clone();
    let on_move = Listener::new(&target, "pointermove", BUBBLE, move |event| {
        let Some(pointer) = event.dyn_ref::<PointerEvent>() else {
            return;
        };
        on_pointer_move(context, &move_control, press, pointer);
    });
    let up_control = control.clone();
    let on_up = Listener::new(&target, "pointerup", BUBBLE, move |event| {
        end_press(context, &up_control, press, &event);
    });
    let on_cancel = Listener::new(&target, "pointercancel", BUBBLE, move |event| {
        end_press(context, &control, press, &event);
    });
    press.update_value(|state| state.listeners = vec![on_move, on_up, on_cancel]);
}

fn on_pointer_move(
    context: SliderContext,
    control: &web_sys::HtmlDivElement,
    press: PressValue,
    event: &PointerEvent,
) {
    let is_pressing = press.with_value(|state| !state.listeners.is_empty());
    if !is_pressing {
        return;
    }
    press.update_value(|state| state.move_count += 1);
    let released = event.buttons() == 0;
    if released {
        end_press(context, control, press, event);
        return;
    }
    let x = f64::from(event.client_x());
    let y = f64::from(event.client_y());
    let Some(finger) = finger_state(context, control, press, x, y) else {
        return;
    };
    let range = context.range.get_untracked();
    let keeps_distance = keeps_min_distance(&finger.values, &range);
    if !keeps_distance {
        return;
    }
    let move_count = press.with_value(|state| state.move_count);
    let is_dragging = context.dragging.get_untracked();
    let is_intentional = move_count > INTENTIONAL_DRAG_COUNT;
    let starts_drag = !is_dragging && is_intentional;
    if starts_drag {
        context.dragging.set(true);
    }
    set_value_from_pointer(context, press, finger, SliderChangeReason::Drag);
}

fn end_press(
    context: SliderContext,
    control: &web_sys::HtmlDivElement,
    press: PressValue,
    event: &web_sys::Event,
) {
    let is_pressing = press.with_value(|state| !state.listeners.is_empty());
    if !is_pressing {
        return;
    }
    context.active.set(None);
    context.dragging.set(false);
    context.pressed_offset.set_value(None);
    let interaction = press.with_value(|state| state.current.clone());
    if let Some(committed) = interaction {
        context.commit.run(committed);
    }
    if let Some(pointer) = event.dyn_ref::<PointerEvent>() {
        let pointer_id = pointer.pointer_id();
        let has_capture = control.has_pointer_capture(pointer_id);
        if has_capture {
            let _ = control.release_pointer_capture(pointer_id);
        }
    }
    context.pressed_index.set_value(None);
    let mut listeners = Vec::new();
    press.update_value(|state| {
        listeners = std::mem::take(&mut state.listeners);
        state.initial = None;
        state.current = None;
    });
    // A listener may be the one running now: it goes once its call is over.
    set_timeout(move || drop(listeners), std::time::Duration::ZERO);
}

/// Base UI's `startPressing`: notes the values and picks the thumb the
/// press moves.
fn start_pressing(context: SliderContext, press: PressValue, x: f64, y: f64) {
    let values = context.values.get_untracked();
    let is_range = values.len() > 1;
    let initial = is_range.then(|| values.clone());
    press.update_value(|state| {
        state.initial = initial;
        state.current = None;
    });
    let vertical = context.is_vertical();
    let pointer = axis_of(x, y, vertical);
    let thumb_count = values.len();
    let distances: Vec<Option<f64>> = (0..thumb_count)
        .map(|index| thumb_distance(context, index, pointer, vertical))
        .collect();
    let pressed = context.pressed_index.get_value();
    let max = context.range.get_untracked().max;
    let closest = pressed_thumb(pressed, &values, max, &distances);
    let changed = closest != pressed;
    if changed {
        update_pressed_thumb(context, closest);
    }
}

fn update_pressed_thumb(context: SliderContext, index: Option<usize>) {
    context.pressed_index.set_value(index);
    let thumb = index.and_then(|index| context.thumb_element(index));
    if thumb.is_none() {
        context.pressed_offset.set_value(None);
    }
}

fn axis_of(x: f64, y: f64, vertical: bool) -> f64 {
    if vertical {
        return y;
    }
    x
}

/// How far the pointer is from a thumb's centre, `None` for a disabled
/// thumb.
fn thumb_distance(
    context: SliderContext,
    index: usize,
    pointer: f64,
    vertical: bool,
) -> Option<f64> {
    let thumb = context.thumb_element(index)?;
    let input = thumb_input_of(&thumb);
    let is_disabled = input.is_some_and(|input| input.disabled());
    if is_disabled {
        return None;
    }
    let midpoint = midpoint_of(&thumb, vertical);
    let distance = (pointer - midpoint).abs();
    Some(distance)
}

fn midpoint_of(element: &Element, vertical: bool) -> f64 {
    let rect = element.get_bounding_client_rect();
    if vertical {
        let sum = rect.top() + rect.bottom();
        return sum / 2.0;
    }
    let sum = rect.left() + rect.right();
    sum / 2.0
}

/// Where a pointer move leads: Base UI's `getFingerState`.
struct Finger {
    values: Vec<f64>,
    thumb_index: usize,
    did_swap: bool,
}

fn finger_state(
    context: SliderContext,
    control: &web_sys::HtmlDivElement,
    press: PressValue,
    x: f64,
    y: f64,
) -> Option<Finger> {
    let thumb_index = context.pressed_index.get_value()?;
    let values = context.values.get_untracked();
    let in_values = thumb_index < values.len();
    if !in_values {
        return None;
    }
    let geometry = control_geometry(control, context.is_vertical());
    let offset = context.pressed_offset.get_value().unwrap_or(0.0);
    let range = context.range.get_untracked();
    let value = pointer_value(&geometry, x, y, offset, &range);
    let is_range = values.len() > 1;
    if !is_range {
        return Some(Finger {
            values: vec![value],
            thumb_index,
            did_swap: false,
        });
    }
    let (current, initial) =
        press.with_value(|state| (state.current.clone(), state.initial.clone()));
    let input = CollisionInput {
        values: &values,
        current: current.as_deref(),
        initial: initial.as_deref(),
        pressed_index: thumb_index,
        next_value: value,
    };
    let behavior = context.collision.get_untracked();
    let outcome = resolve_thumb_collision(behavior, input, &range);
    Some(Finger {
        values: outcome.values,
        thumb_index: outcome.thumb_index,
        did_swap: outcome.did_swap,
    })
}

fn set_value_from_pointer(
    context: SliderContext,
    press: PressValue,
    finger: Finger,
    reason: SliderChangeReason,
) {
    let applied = context
        .change
        .run((finger.values.clone(), finger.thumb_index, reason));
    if !applied {
        return;
    }
    press.update_value(|state| state.current = Some(finger.values));
    if finger.did_swap {
        update_pressed_thumb(context, Some(finger.thumb_index));
        context.focus_thumb(finger.thumb_index);
    }
}

/// The control's box and the border and padding on its axis.
fn control_geometry(control: &web_sys::HtmlDivElement, vertical: bool) -> ControlGeometry {
    let rect = control.get_bounding_client_rect();
    let (start, end) = axis_sides(vertical);
    let offset_start = side_offset(control, start);
    let offset_end = side_offset(control, end);
    ControlGeometry {
        left: rect.left(),
        right: rect.right(),
        bottom: rect.bottom(),
        width: rect.width(),
        height: rect.height(),
        offset_start,
        offset_end,
        vertical,
        rtl: false,
    }
}

fn axis_sides(vertical: bool) -> (&'static str, &'static str) {
    if vertical {
        return ("top", "bottom");
    }
    ("inline-start", "inline-end")
}

/// The border and padding of `control` on one side, as Base UI's
/// `getControlOffset` reads them.
fn side_offset(control: &web_sys::HtmlDivElement, side: &str) -> f64 {
    let Ok(Some(styles)) = window().get_computed_style(control) else {
        return 0.0;
    };
    let border_name = format!("border-{side}-width");
    let padding_name = format!("padding-{side}");
    let border = styles.get_property_value(&border_name).unwrap_or_default();
    let padding = styles.get_property_value(&padding_name).unwrap_or_default();
    let border_size = parse_size(&border);
    let padding_size = parse_size(&padding);
    border_size + padding_size
}

/// `parseFloat` of a computed length, 0 when it is no number.
fn parse_size(value: &str) -> f64 {
    let number = value.trim_end_matches("px");
    number.parse().unwrap_or(0.0)
}

fn is_disabled_thumb(context: SliderContext, target: Option<&EventTarget>) -> bool {
    let Some(target) = target else {
        return false;
    };
    let Some(node) = target.dyn_ref::<web_sys::Node>() else {
        return false;
    };
    let thumbs = context
        .thumbs
        .with_value(|thumbs| thumbs.values().copied().collect::<Vec<_>>());
    thumbs.iter().any(|thumb| {
        let Some(element) = thumb.get_untracked() else {
            return false;
        };
        let holds = element.contains(Some(node));
        let input = thumb_input_of(&element);
        let is_disabled = input.is_some_and(|input| input.disabled());
        holds && is_disabled
    })
}

fn thumb_holds_focus(context: SliderContext, index: usize) -> bool {
    let Some(thumb) = context.thumb_element(index) else {
        return false;
    };
    let focused = document().active_element();
    let Some(focused) = focused else {
        return false;
    };
    let focused_node: &web_sys::Node = focused.as_ref();
    thumb.contains(Some(focused_node))
}

fn thumb_input_of(thumb: &Element) -> Option<HtmlInputElement> {
    let found = thumb.query_selector("input[type=\"range\"]").ok()??;
    found.dyn_into::<HtmlInputElement>().ok()
}

/// Sets `focusVisible`, which web-sys does not know yet.
fn set_focus_visible(options: &FocusOptions, visible: bool) {
    let key = JsValue::from_str("focusVisible");
    let value = JsValue::from_bool(visible);
    let _ = js_sys::Reflect::set(options, &key, &value);
}

/// Base UI's `Slider.Track`: the `<div>` that holds the indicator and the
/// thumbs.
#[component]
pub fn SliderTrack(
    /// The classes of the `<div>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The indicator and the thumbs.
    children: Children,
) -> impl IntoView {
    let context = expect_context::<SliderContext>();

    view! {
        <div
            data-orientation=move || context.orientation.get().as_str()
            data-disabled=move || present_when(context.disabled.get())
            data-dragging=move || present_when(context.dragging.get())
            style="position:relative"
            class=move || class.get()
        >
            {children()}
        </div>
    }
}

/// Base UI's `Slider.Indicator`: the `<div>` that fills the track up to the
/// thumb, or between the thumbs of a range.
#[component]
pub fn SliderIndicator(
    /// The classes of the `<div>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
) -> impl IntoView {
    let context = expect_context::<SliderContext>();
    let style = move || {
        let values = context.values.get();
        let range = context.range.get();
        let vertical = context.orientation.get() == Orientation::Vertical;
        let first = values.first().copied().unwrap_or(range.min);
        let last = values.last().copied().unwrap_or(range.min);
        let start = value_to_percent(first, range.min, range.max);
        let end = value_to_percent(last, range.min, range.max);
        let is_range = values.len() > 1;
        indicator_style(start, end, is_range, vertical)
    };

    view! {
        <div
            data-orientation=move || context.orientation.get().as_str()
            data-disabled=move || present_when(context.disabled.get())
            data-dragging=move || present_when(context.dragging.get())
            style=style
            class=move || class.get()
        ></div>
    }
}

/// Base UI's `Slider.Thumb`: the `<div>` at the value of thumb `index`,
/// holding the `<input type="range">` that takes the focus and the keys.
///
/// `aria_label` names the input; `value_text` writes its `aria-valuetext`
/// from the formatted value, the value and the index, as Base UI's
/// `getAriaValueText`.
#[component]
pub fn SliderThumb(
    /// Which value the thumb shows, from 0.
    #[prop(optional)]
    index: usize,
    /// The input's accessible name.
    #[prop(into, optional)]
    aria_label: MaybeProp<String>,
    /// Writes the input's `aria-valuetext`.
    #[prop(into, optional)]
    value_text: Option<Callback<(String, f64, usize), String>>,
    /// The classes of the `<div>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// Content drawn inside the thumb, before the input.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let context = expect_context::<SliderContext>();
    let thumb_node = NodeRef::<html::Div>::new();
    context.thumbs.update_value(|thumbs| {
        thumbs.insert(index, thumb_node);
    });
    on_cleanup(move || {
        context.thumbs.update_value(|thumbs| {
            thumbs.remove(&index);
        });
    });
    let thumb_id = use_id();
    let input_id = use_id();
    let thumb_value = Signal::derive(move || {
        let values = context.values.get();
        let range = context.range.get();
        values.get(index).copied().unwrap_or(range.min)
    });
    let style = move || {
        let values = context.values.get();
        let range = context.range.get();
        let value = thumb_value.get();
        let percent = value_to_percent(value, range.min, range.max);
        let vertical = context.orientation.get() == Orientation::Vertical;
        let is_range = values.len() > 1;
        let active = context.active.get();
        let last_used = context.last_used.get();
        let layer = thumb_z_index(is_range, index, active, last_used);
        thumb_style(percent, vertical, false, layer)
    };
    let value_text_of = move || {
        let values = context.values.get();
        let value = thumb_value.get();
        match value_text {
            Some(write) => {
                let formatted = formatted_number(value, context.format.as_ref());
                Some(write.run((formatted, value, index)))
            }
            None => formatted_value_text(&values, index, context.format.as_ref()),
        }
    };
    let pointer_down = move |event: ev::PointerEvent| {
        let is_disabled = context.disabled.get_untracked();
        if is_disabled {
            return;
        }
        let Some(thumb) = thumb_node.get_untracked() else {
            return;
        };
        context.pressed_index.set_value(Some(index));
        let vertical = context.is_vertical();
        let midpoint = midpoint_of(&thumb, vertical);
        let x = f64::from(event.client_x());
        let y = f64::from(event.client_y());
        let pointer = axis_of(x, y, vertical);
        let offset = pointer - midpoint;
        context.pressed_offset.set_value(Some(offset));
    };
    let focus = move |_: ev::FocusEvent| {
        context.active.set(Some(index));
        context.last_used.set(Some(index));
    };
    let blur_input = move |_: ev::FocusEvent| {
        context.active.set(None);
    };
    let change = move |event: ev::Event| {
        let Some(input) = input_of(&event) else {
            return;
        };
        let typed = input.value_as_number();
        context.input_change(typed, index, SliderChangeReason::InputChange);
    };
    let key_down = move |event: ev::KeyboardEvent| {
        on_thumb_key_down(context, index, &event);
    };
    let orientation_text = move || context.orientation.get().as_str();
    let input_style = move || {
        let vertical = context.orientation.get() == Orientation::Vertical;
        if vertical {
            return format!("{THUMB_INPUT_STYLE};writing-mode:vertical-lr");
        }
        THUMB_INPUT_STYLE.to_string()
    };

    view! {
        <div
            node_ref=thumb_node
            data-orientation=orientation_text
            data-disabled=move || present_when(context.disabled.get())
            data-dragging=move || present_when(context.dragging.get())
            data-index=index
            id=thumb_id
            style=style
            class=move || class.get()
            on:pointerdown=pointer_down
        >
            {children.map(|children| children())}
            <input
                aria-label=move || aria_label.get()
                aria-orientation=orientation_text
                aria-valuenow=move || number_attribute(thumb_value.get())
                aria-valuetext=value_text_of
                disabled=move || context.disabled.get()
                id=input_id
                max=move || number_attribute(context.range.get().max)
                min=move || number_attribute(context.range.get().min)
                name=move || context.name.get()
                step=move || number_attribute(context.range.get().step)
                style=input_style
                type="range"
                prop:value=move || number_attribute(thumb_value.get())
                value=number_attribute(thumb_value.get_untracked())
                on:focus=focus
                on:blur=blur_input
                on:change=change
                on:keydown=key_down
            />
        </div>
    }
}

fn input_of(event: &ev::Event) -> Option<HtmlInputElement> {
    let target = event.current_target()?;
    target.dyn_into::<HtmlInputElement>().ok()
}

/// Base UI's thumb `onKeyDown`: the key's value, with the focus ring shown
/// even when a pointer focused the thumb.
fn on_thumb_key_down(context: SliderContext, index: usize, event: &ev::KeyboardEvent) {
    let was_handled = event.default_prevented();
    if was_handled {
        return;
    }
    let key = event.key();
    let Some(slider_key) = SliderKey::from_key(&key) else {
        return;
    };
    if slider_key.is_composite() {
        event.stop_propagation();
    }
    let press = KeyPress {
        key: slider_key,
        shift: event.shift_key(),
        rtl: false,
    };
    let values = context.values.get_untracked();
    let range = context.range.get_untracked();
    let next = key_value(press, index, &values, &range);
    if let Some(input) = input_of(event) {
        show_focus_ring(&input);
    }
    context.input_change(next, index, SliderChangeReason::Keyboard);
    event.prevent_default();
}

/// Focuses `input` again with its focus ring when the ring is not showing.
fn show_focus_ring(input: &HtmlInputElement) {
    let shows_ring = input.matches(":focus-visible").unwrap_or(true);
    if shows_ring {
        return;
    }
    let _ = input.blur();
    let options = FocusOptions::new();
    options.set_prevent_scroll(true);
    set_focus_visible(&options, true);
    let _ = input.focus_with_options(&options);
}

/// A number as React writes it in an attribute.
fn number_attribute(value: f64) -> String {
    ndekoui_core::progress::number_text(value)
}

fn present_when(condition: bool) -> Option<&'static str> {
    if condition {
        return Some(PRESENT);
    }
    None
}

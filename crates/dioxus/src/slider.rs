//! The headless slider: Base UI's `Slider.Root`, `Slider.Control`,
//! `Slider.Track`, `Slider.Indicator` and `Slider.Thumb`, for Dioxus.
//!
//! ```ignore
//! use ndekoui_dioxus::slider::{
//!     Slider, SliderControl, SliderIndicator, SliderThumb, SliderTrack,
//! };
//!
//! rsx! {
//!     Slider { default_value: vec![8.0, 24.0], max: 40.0,
//!         SliderControl {
//!             SliderTrack {
//!                 SliderIndicator {}
//!                 SliderThumb { index: 0, aria_label: "Shortest estimate" }
//!                 SliderThumb { index: 1, aria_label: "Longest estimate" }
//!             }
//!         }
//!     }
//! }
//! ```
//!
//! Each thumb holds a hidden `<input type="range">` that takes the focus
//! and the keys: the arrows move by the step, Shift and the page keys by the
//! large step, Home and End to the bounds or the neighbours. A press on the
//! control moves the closest thumb under the pointer and drags it: the
//! control takes a `data-ndekoui-slider` mark once it has mounted, and a
//! script follows the pointer from it.

use dioxus::document::{Eval, EvalError};
use dioxus::prelude::*;
use ndekoui_core::Orientation;
use ndekoui_core::number_format::NumberFormatOptions;
use ndekoui_core::slider::{
    CollisionInput, ControlGeometry, INTENTIONAL_DRAG_COUNT, KeyPress, SliderKey, SliderRange,
    formatted_number, formatted_value_text, indicator_style, keeps_min_distance, key_value,
    pointer_value, resolve_thumb_collision, shown_values, slider_value, thumb_style, thumb_z_index,
    value_to_percent,
};
pub use ndekoui_core::slider::{SliderChangeReason, ThumbCollision};
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};

use crate::button::presence;
use crate::id::use_id;

const SCRIPT: &str = include_str!("slider.js");
const MARK_SLOT: &str = "__MARK__";
const ID_SLOT: &str = "__ID__";

/// Base UI's `visuallyHidden`, stretched over the thumb so a screen reader's
/// focus ring matches the thumb.
const THUMB_INPUT_STYLE: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:100%;height:100%;margin:0;position:fixed;top:0;left:0";

/// Focuses the input `__ID__` again with its focus ring, when the ring is
/// not showing, as Base UI's thumb does after a key.
const SHOW_FOCUS_RING: &str = r#"
const input = document.getElementById("__ID__");
if (input && !input.matches(":focus-visible")) {
  input.blur();
  input.focus({ preventScroll: true, focusVisible: true });
}
return true;
"#;

/// The number of the next slider, for its mark.
static NEXT_SLIDER: AtomicU64 = AtomicU64::new(0);

/// What a press on the control follows while the pointer is down.
#[derive(Clone, Default)]
struct Press {
    /// How many times the pointer moved since it went down.
    move_count: u32,
    /// The values when the press started, for a range.
    initial: Option<Vec<f64>>,
    /// The values the last move gave.
    current: Option<Vec<f64>>,
    /// The thumb the press moves.
    thumb: Option<usize>,
    /// How far from the pressed thumb's centre the pointer went down.
    offset: Option<f64>,
    /// Whether the pointer is down.
    is_pressing: bool,
}

/// What the parts of a slider share.
#[derive(Clone, Copy)]
struct SliderContext {
    values: Memo<Vec<f64>>,
    range: Memo<SliderRange>,
    orientation: Memo<Orientation>,
    disabled: Memo<bool>,
    name: Memo<Option<String>>,
    collision: Memo<ThumbCollision>,
    dragging: Signal<bool>,
    active: Signal<Option<usize>>,
    last_used: Signal<Option<usize>>,
    press: CopyValue<Press>,
    script: CopyValue<Option<Eval>>,
    change: Callback<(Vec<f64>, usize, SliderChangeReason), bool>,
    commit: Callback<Vec<f64>>,
    /// How the thumbs write their values for assistive technology.
    format: CopyValue<Option<NumberFormatOptions>>,
}

impl SliderContext {
    /// Base UI's `handleInputChange`: the thumb at `index` takes `input`,
    /// from a key or the input itself, and the change is committed at once.
    fn input_change(&self, input: f64, index: usize, reason: SliderChangeReason) {
        let values = self.values.peek().clone();
        let range = *self.range.peek();
        let next = slider_value(input, index, &values, &range);
        let keeps_distance = keeps_min_distance(&next, &range);
        if !keeps_distance {
            return;
        }
        let applied = self.change.call((next.clone(), index, reason));
        if applied {
            self.commit.call(next);
        }
    }
}

/// The bounds and the steps of a slider, as props carry them.
#[derive(Clone, Copy, Debug, PartialEq)]
struct RangeProps {
    min: f64,
    max: f64,
    step: f64,
    large_step: f64,
    min_steps_between_values: f64,
}

/// Base UI's `Slider.Root`: a `<div role="group">` holding one value per
/// thumb. A single thumb takes `vec![40.0]`, a range one value per thumb.
///
/// `value` makes the slider show the caller's values, and `default_value`
/// gives the values it starts with. Other attributes reach the `<div>`.
#[component]
pub fn Slider(
    /// The values, held by the caller.
    value: Option<Vec<f64>>,
    /// The values the slider starts with, when the caller does not hold
    /// them. The minimum when left out.
    default_value: Option<Vec<f64>>,
    /// The smallest value, 0 by default.
    #[props(default = 0.0)]
    min: f64,
    /// The largest value, 100 by default.
    #[props(default = 100.0)]
    max: f64,
    /// The step every value lands on, 1 by default.
    #[props(default = 1.0)]
    step: f64,
    /// The step of Page Up, Page Down and the arrows with Shift, 10 by
    /// default.
    #[props(default = 10.0)]
    large_step: f64,
    /// How many steps two thumbs of a range keep between them.
    #[props(default)]
    min_steps_between_values: f64,
    /// Which way the slider runs.
    #[props(default)]
    orientation: Orientation,
    /// Whether the slider ignores the user.
    #[props(default)]
    disabled: bool,
    /// The name of the thumbs' inputs, for a form.
    #[props(into)]
    name: Option<String>,
    /// What happens when a dragged thumb reaches its neighbour.
    #[props(default)]
    thumb_collision: ThumbCollision,
    /// Runs with the new values each time the user moves a thumb.
    on_value_change: Option<EventHandler<Vec<f64>>>,
    /// Runs with the new values and why they changed, as the details of
    /// Base UI's `onValueChange`.
    on_value_change_details: Option<EventHandler<(Vec<f64>, SliderChangeReason)>>,
    /// Runs with the values once the user lets go of a thumb or a key
    /// moved one.
    on_value_committed: Option<EventHandler<Vec<f64>>>,
    /// The classes of the `<div>`.
    #[props(into)]
    class: Option<String>,
    /// How the thumbs write their values in `aria-valuetext`, as Base UI's
    /// `format`.
    format: Option<NumberFormatOptions>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    /// The control, with the track and the thumbs inside.
    children: Element,
) -> Element {
    let range_props = RangeProps {
        min,
        max,
        step,
        large_step,
        min_steps_between_values,
    };
    let range = use_memo(use_reactive((&range_props,), |(props,)| SliderRange {
        min: props.min,
        max: props.max,
        step: props.step,
        large_step: props.large_step,
        min_steps_between_values: props.min_steps_between_values,
    }));
    let mut held = use_signal(|| {
        let starting = default_value.clone();
        starting.unwrap_or_else(|| vec![min])
    });
    let values = use_memo(use_reactive((&value,), move |(value,)| {
        let own = held();
        let raw = value.unwrap_or(own);
        let bounds = range();
        shown_values(&raw, &bounds)
    }));
    let orientation_memo = use_memo(use_reactive((&orientation,), |(orientation,)| orientation));
    let disabled_memo = use_memo(use_reactive((&disabled,), |(disabled,)| disabled));
    let name_memo = use_memo(use_reactive((&name,), |(name,)| name));
    let collision = use_memo(use_reactive((&thumb_collision,), |(collision,)| collision));
    let change = use_callback(
        move |(next, _index, reason): (Vec<f64>, usize, SliderChangeReason)| {
            let current = values.peek().clone();
            let is_same = next == current;
            let is_invalid = next.iter().any(|value| value.is_nan());
            let ignored = is_same || is_invalid;
            if ignored {
                return false;
            }
            if let Some(handler) = on_value_change {
                handler.call(next.clone());
            }
            if let Some(handler) = on_value_change_details {
                handler.call((next.clone(), reason));
            }
            held.set(next);
            true
        },
    );
    let commit = use_callback(move |committed: Vec<f64>| {
        if let Some(handler) = on_value_committed {
            handler.call(committed);
        }
    });
    let dragging = use_signal(|| false);
    let active = use_signal(|| None);
    let context = use_context_provider(|| SliderContext {
        values,
        range,
        orientation: orientation_memo,
        disabled: disabled_memo,
        name: name_memo,
        collision,
        dragging,
        active,
        last_used: Signal::new(None),
        press: CopyValue::new(Press::default()),
        script: CopyValue::new(None),
        change,
        commit,
        format: CopyValue::new(format),
    });
    let mut shown_format = context.format;
    shown_format.set(format);
    use_effect(move || {
        let is_disabled = disabled_memo();
        if !is_disabled {
            return;
        }
        let mut active = context.active;
        active.set(None);
    });
    let id = use_id();
    let orientation_text = orientation.as_str();
    let is_dragging = dragging();

    rsx! {
        div {
            "data-orientation": orientation_text,
            "data-disabled": presence(disabled),
            "data-dragging": presence(is_dragging),
            id,
            role: "group",
            class,
            ..attributes,
            {children}
        }
    }
}

/// The control's box and the border and padding on its axis, as the script
/// reads them.
#[derive(Clone, Copy, Debug, Deserialize)]
struct GeometryReading {
    left: f64,
    right: f64,
    bottom: f64,
    width: f64,
    height: f64,
    offset_start: f64,
    offset_end: f64,
    vertical: bool,
}

impl GeometryReading {
    fn geometry(self) -> ControlGeometry {
        ControlGeometry {
            left: self.left,
            right: self.right,
            bottom: self.bottom,
            width: self.width,
            height: self.height,
            offset_start: self.offset_start,
            offset_end: self.offset_end,
            vertical: self.vertical,
            rtl: false,
        }
    }
}

/// What Rust tells the script.
#[derive(Clone, Copy, Debug, Serialize)]
struct ScriptMessage {
    /// Stop following the control.
    close: bool,
    /// The thumb to focus, after a drag moved on to it.
    focus: Option<usize>,
}

/// A pointer event the script sends.
#[derive(Clone, Debug, Deserialize)]
struct PointerReading {
    kind: String,
    x: f64,
    y: f64,
    buttons: u16,
    thumb: Option<usize>,
    offset: Option<f64>,
    geometry: GeometryReading,
}

/// Base UI's `Slider.Control`: the `<div>` a pointer presses to move the
/// closest thumb and drag it.
#[component]
pub fn SliderControl(
    /// The classes of the `<div>`.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    /// The track.
    children: Element,
) -> Element {
    let context = use_context::<SliderContext>();
    let number = use_hook(|| NEXT_SLIDER.fetch_add(1, Ordering::Relaxed));
    let mut is_mounted = use_signal(|| false);
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let has_mounted = is_mounted();
        if !has_mounted {
            return;
        }
        open_script(context, number);
    });
    use_drop(move || close_script(context.script));
    let has_mounted = is_mounted();
    let mark = has_mounted.then(|| number.to_string());
    let orientation_text = context.orientation.read().as_str();
    let is_disabled = *context.disabled.read();
    let is_dragging = *context.dragging.read();

    rsx! {
        div {
            "data-orientation": orientation_text,
            "data-disabled": presence(is_disabled),
            "data-dragging": presence(is_dragging),
            "data-ndekoui-slider": mark,
            class,
            onmounted: move |_| is_mounted.set(true),
            ..attributes,
            {children}
        }
    }
}

/// Starts the script that follows the control's presses, once.
fn open_script(context: SliderContext, number: u64) {
    let is_open = context.script.peek().is_some();
    if is_open {
        return;
    }
    let mark = number.to_string();
    let source = SCRIPT.replace(MARK_SLOT, &mark);
    let opened = document::eval(&source);
    let mut stored = context.script;
    stored.set(Some(opened));
    spawn(listen(opened, context));
}

/// Tells the script to stop following the control.
fn close_script(script: CopyValue<Option<Eval>>) {
    let opened = script.try_peek();
    let Ok(opened) = opened else {
        return;
    };
    let Some(opened) = *opened else {
        return;
    };
    let message = ScriptMessage {
        close: true,
        focus: None,
    };
    let _ = opened.send(message);
}

/// Handles the script's pointer events for as long as the control lives.
async fn listen(mut script: Eval, context: SliderContext) {
    loop {
        let received = script.recv::<PointerReading>().await;
        match received {
            Ok(reading) => on_pointer(context, reading),
            Err(EvalError::Finished | EvalError::Unsupported) => return,
            Err(_) => continue,
        }
    }
}

fn on_pointer(context: SliderContext, reading: PointerReading) {
    match reading.kind.as_str() {
        "down" => on_pointer_down(context, &reading),
        "move" => on_pointer_move(context, &reading),
        _ => end_press(context),
    }
}

/// Base UI's control `onPointerDown`, once the script picked the thumb.
fn on_pointer_down(context: SliderContext, reading: &PointerReading) {
    let is_disabled = *context.disabled.peek();
    if is_disabled {
        return;
    }
    let values = context.values.peek().clone();
    let is_range = values.len() > 1;
    let initial = is_range.then(|| values.clone());
    let mut press = context.press;
    press.set(Press {
        move_count: 0,
        initial,
        current: None,
        thumb: reading.thumb,
        offset: reading.offset,
        is_pressing: true,
    });
    let Some(finger) = finger_state(context, reading) else {
        return;
    };
    let mut dragging = context.dragging;
    dragging.set(true);
    let pressed_on_thumb = reading.offset.is_some();
    if !pressed_on_thumb {
        set_value_from_pointer(context, finger, SliderChangeReason::TrackPress);
    }
}

fn on_pointer_move(context: SliderContext, reading: &PointerReading) {
    let is_pressing = context.press.peek().is_pressing;
    if !is_pressing {
        return;
    }
    let mut press = context.press;
    press.write().move_count += 1;
    let released = reading.buttons == 0;
    if released {
        end_press(context);
        return;
    }
    let Some(finger) = finger_state(context, reading) else {
        return;
    };
    let range = *context.range.peek();
    let keeps_distance = keeps_min_distance(&finger.values, &range);
    if !keeps_distance {
        return;
    }
    let move_count = context.press.peek().move_count;
    let is_dragging = *context.dragging.peek();
    let is_intentional = move_count > INTENTIONAL_DRAG_COUNT;
    let starts_drag = !is_dragging && is_intentional;
    if starts_drag {
        let mut dragging = context.dragging;
        dragging.set(true);
    }
    set_value_from_pointer(context, finger, SliderChangeReason::Drag);
}

fn end_press(context: SliderContext) {
    let is_pressing = context.press.peek().is_pressing;
    if !is_pressing {
        return;
    }
    let mut active = context.active;
    active.set(None);
    let mut dragging = context.dragging;
    dragging.set(false);
    let interaction = context.press.peek().current.clone();
    if let Some(committed) = interaction {
        context.commit.call(committed);
    }
    let mut press = context.press;
    press.set(Press::default());
}

/// Where a pointer move leads: Base UI's `getFingerState`.
struct Finger {
    values: Vec<f64>,
    thumb_index: usize,
    did_swap: bool,
}

fn finger_state(context: SliderContext, reading: &PointerReading) -> Option<Finger> {
    let press = context.press.peek().clone();
    let thumb_index = press.thumb?;
    let values = context.values.peek().clone();
    let in_values = thumb_index < values.len();
    if !in_values {
        return None;
    }
    let geometry = reading.geometry.geometry();
    let offset = press.offset.unwrap_or(0.0);
    let range = *context.range.peek();
    let value = pointer_value(&geometry, reading.x, reading.y, offset, &range);
    let is_range = values.len() > 1;
    if !is_range {
        return Some(Finger {
            values: vec![value],
            thumb_index,
            did_swap: false,
        });
    }
    let input = CollisionInput {
        values: &values,
        current: press.current.as_deref(),
        initial: press.initial.as_deref(),
        pressed_index: thumb_index,
        next_value: value,
    };
    let behavior = *context.collision.peek();
    let outcome = resolve_thumb_collision(behavior, input, &range);
    Some(Finger {
        values: outcome.values,
        thumb_index: outcome.thumb_index,
        did_swap: outcome.did_swap,
    })
}

fn set_value_from_pointer(context: SliderContext, finger: Finger, reason: SliderChangeReason) {
    let applied = context
        .change
        .call((finger.values.clone(), finger.thumb_index, reason));
    if !applied {
        return;
    }
    let mut press = context.press;
    press.write().current = Some(finger.values);
    if !finger.did_swap {
        return;
    }
    let thumb = Some(finger.thumb_index);
    let mut press = context.press;
    {
        let mut state = press.write();
        state.thumb = thumb;
        state.offset = None;
    }
    let script = *context.script.peek();
    if let Some(script) = script {
        let message = ScriptMessage {
            close: false,
            focus: thumb,
        };
        let _ = script.send(message);
    }
}

/// Base UI's `Slider.Track`: the `<div>` that holds the indicator and the
/// thumbs.
#[component]
pub fn SliderTrack(
    /// The classes of the `<div>`.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    /// The indicator and the thumbs.
    children: Element,
) -> Element {
    let context = use_context::<SliderContext>();
    let orientation_text = context.orientation.read().as_str();
    let is_disabled = *context.disabled.read();
    let is_dragging = *context.dragging.read();

    rsx! {
        div {
            "data-orientation": orientation_text,
            "data-disabled": presence(is_disabled),
            "data-dragging": presence(is_dragging),
            style: "position:relative",
            class,
            ..attributes,
            {children}
        }
    }
}

/// Base UI's `Slider.Indicator`: the `<div>` that fills the track up to the
/// thumb, or between the thumbs of a range.
#[component]
pub fn SliderIndicator(
    /// The classes of the `<div>`.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let context = use_context::<SliderContext>();
    let values = context.values.read().clone();
    let range = *context.range.read();
    let orientation = *context.orientation.read();
    let vertical = orientation == Orientation::Vertical;
    let first = values.first().copied().unwrap_or(range.min);
    let last = values.last().copied().unwrap_or(range.min);
    let start = value_to_percent(first, range.min, range.max);
    let end = value_to_percent(last, range.min, range.max);
    let is_range = values.len() > 1;
    let style = indicator_style(start, end, is_range, vertical);
    let is_disabled = *context.disabled.read();
    let is_dragging = *context.dragging.read();

    rsx! {
        div {
            "data-orientation": orientation.as_str(),
            "data-disabled": presence(is_disabled),
            "data-dragging": presence(is_dragging),
            style,
            class,
            ..attributes,
        }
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
    #[props(default)]
    index: usize,
    /// The input's accessible name.
    #[props(into)]
    aria_label: Option<String>,
    /// Writes the input's `aria-valuetext`.
    value_text: Option<Callback<(String, f64, usize), String>>,
    /// The classes of the `<div>`.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    /// Content drawn inside the thumb, before the input.
    children: Element,
) -> Element {
    let context = use_context::<SliderContext>();
    let thumb_id = use_id();
    let input_id = use_id();
    let values = context.values.read().clone();
    let range = *context.range.read();
    let orientation = *context.orientation.read();
    let vertical = orientation == Orientation::Vertical;
    let thumb_value = values.get(index).copied().unwrap_or(range.min);
    let percent = value_to_percent(thumb_value, range.min, range.max);
    let is_range = values.len() > 1;
    let active = *context.active.read();
    let last_used = *context.last_used.read();
    let layer = thumb_z_index(is_range, index, active, last_used);
    let style = thumb_style(percent, vertical, false, layer);
    let value_text_written = match value_text {
        Some(write) => {
            let format = *context.format.peek();
            let formatted = formatted_number(thumb_value, format.as_ref());
            Some(write.call((formatted, thumb_value, index)))
        }
        None => {
            let format = *context.format.peek();
            formatted_value_text(&values, index, format.as_ref())
        }
    };
    let input_style = thumb_input_style(vertical);
    let is_disabled = *context.disabled.read();
    let is_dragging = *context.dragging.read();
    let name = context.name.read().clone();
    let value_number = number_attribute(thumb_value);
    let max_number = number_attribute(range.max);
    let min_number = number_attribute(range.min);
    let step_number = number_attribute(range.step);
    let focused_input_id = input_id.clone();

    let focus = move |_: FocusEvent| {
        let mut active = context.active;
        active.set(Some(index));
        let mut last_used = context.last_used;
        last_used.set(Some(index));
    };
    let blur = move |_: FocusEvent| {
        let mut active = context.active;
        active.set(None);
    };
    let change = move |event: FormEvent| {
        let typed = event.value();
        let Ok(number) = typed.parse::<f64>() else {
            return;
        };
        context.input_change(number, index, SliderChangeReason::InputChange);
    };
    let key_down = move |event: KeyboardEvent| {
        let key = event.key().to_string();
        let Some(slider_key) = SliderKey::from_key(&key) else {
            return;
        };
        if slider_key.is_composite() {
            event.stop_propagation();
        }
        let modifiers = event.modifiers();
        let press = KeyPress {
            key: slider_key,
            shift: modifiers.shift(),
            rtl: false,
        };
        let values = context.values.peek().clone();
        let range = *context.range.peek();
        let next = key_value(press, index, &values, &range);
        show_focus_ring(&focused_input_id);
        context.input_change(next, index, SliderChangeReason::Keyboard);
        event.prevent_default();
    };

    rsx! {
        div {
            "data-orientation": orientation.as_str(),
            "data-disabled": presence(is_disabled),
            "data-dragging": presence(is_dragging),
            "data-index": index,
            id: thumb_id,
            style,
            class,
            ..attributes,
            {children}
            input {
                aria_label,
                aria_orientation: orientation.as_str(),
                aria_valuenow: value_number.clone(),
                aria_valuetext: value_text_written,
                disabled: is_disabled,
                id: input_id,
                max: max_number,
                min: min_number,
                name,
                step: step_number,
                style: input_style,
                r#type: "range",
                value: value_number,
                onfocus: focus,
                onblur: blur,
                onchange: change,
                onkeydown: key_down,
            }
        }
    }
}

fn thumb_input_style(vertical: bool) -> String {
    if vertical {
        return format!("{THUMB_INPUT_STYLE};writing-mode:vertical-lr");
    }
    THUMB_INPUT_STYLE.to_string()
}

/// Focuses the input again with its focus ring when the ring is not
/// showing.
fn show_focus_ring(input_id: &str) {
    let script = SHOW_FOCUS_RING.replace(ID_SLOT, input_id);
    let _ = document::eval(&script);
}

/// A number as React writes it in an attribute.
fn number_attribute(value: f64) -> String {
    ndekoui_core::progress::number_text(value)
}

//! The headless number field: Base UI's `NumberField.Root`, `Group`,
//! `Input`, `Increment` and `Decrement`, for Dioxus.
//!
//! ```ignore
//! use ndekoui_dioxus::number_field::{
//!     NumberField, NumberFieldDecrement, NumberFieldGroup, NumberFieldIncrement,
//!     NumberFieldInput,
//! };
//!
//! rsx! {
//!     NumberField { default_value: 2048.0, min: 0.0,
//!         NumberFieldGroup {
//!             NumberFieldDecrement { aria_label: "Decrease storage", "−" }
//!             NumberFieldInput {}
//!             NumberFieldIncrement { aria_label: "Increase storage", "+" }
//!         }
//!     }
//! }
//! ```
//!
//! The input shows the value in its format and reads back what is typed
//! or pasted, refusing what no number has. The arrows step it, Shift by
//! ten and Alt by a tenth, Home and End go to the bounds, and leaving the
//! input writes the value again in its format. A stepper steps once on a
//! press and again and again while it is held, and turns off at its bound.
//! A hidden `<input type="number">` after the root holds the value for a
//! form. Inside a `Field`, the input is the field's control. The page
//! answers the selection and the pasted text in the browser; elsewhere a
//! paste goes through as typing.

use dioxus::core::Task;
use dioxus::html::input_data::MouseButton;
use dioxus::prelude::*;
use ndekoui_core::field::FieldState;
use ndekoui_core::number_field::{
    NumberFieldBlur, NumberFieldKey, NumberFieldKeyAction, NumberFieldRules, attribute_text_of,
    is_change,
};
pub use ndekoui_core::number_field::NumberFieldChangeReason;
use ndekoui_core::number_format::{NumberFormatOptions, NumberLocale};

use crate::effect::{Timer, start_timeout};
use crate::field::{FieldContext, control_state_of};
use crate::labelable::{Labelable, use_labelable_id};
use crate::time::{Ticker, wait_ms};

/// Base UI's `visuallyHidden`, for the hidden input of a field without a
/// name.
const HIDDEN_STYLE: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:0;position:fixed;top:0;left:0";
const STEPPER_STYLE: &str = "-webkit-user-select:none;user-select:none";
const ROLE_DESCRIPTION: &str = "Number field";
const OFF: &str = "off";
const INCREASE: &str = "Increase";
const DECREASE: &str = "Decrease";
/// How long a stepper waits before it repeats, then between two repeats.
const START_DELAY_MS: u64 = 400;
const TICK_DELAY_MS: u64 = 60;
/// How long a touch waits to tell a hold from a scroll.
const TOUCH_TIMEOUT_MS: u64 = 50;
/// The moves after a touch that make it a scroll.
const MAX_POINTER_MOVES_AFTER_TOUCH: u32 = 3;
/// How far a touch moves before it stops a hold.
const SCROLL_DISTANCE: f64 = 8.0;
const TOUCH: &str = "touch";
const PEN: &str = "pen";

/// Focuses the input whose id arrives, with the caret at the end of its
/// text.
const FOCUS_INPUT: &str = r#"
const id = await dioxus.recv();
const input = document.getElementById(id);
if (input) {
  const length = input.value.length;
  input.setSelectionRange(length, length);
  input.focus();
}
"#;

/// Writes the text that arrives in the input whose id arrives, and puts
/// the caret where it is told, when it is told.
const WRITE_TEXT: &str = r#"
const [id, text, caret] = await dioxus.recv();
const input = document.getElementById(id);
if (input) {
  input.value = text;
  if (caret !== null) {
    input.setSelectionRange(caret, caret);
  }
}
"#;

/// Says when the pointer is released anywhere on the page, and keeps the
/// context menu shut until then, as a long touch would open it.
const WAIT_FOR_RELEASE: &str = r#"
const blockMenu = (event) => event.preventDefault();
window.addEventListener("contextmenu", blockMenu);
window.addEventListener(
  "pointerup",
  () => {
    window.removeEventListener("contextmenu", blockMenu);
    dioxus.send(true);
  },
  { once: true },
);
"#;

/// What the root tells its parts.
#[derive(Clone, Copy)]
struct NumberFieldContext {
    rules: Memo<NumberFieldRules>,
    /// The input's id, which the steppers' `aria-controls` names.
    id: Memo<String>,
    /// The caller's value, when it holds it.
    held: Memo<Option<f64>>,
    is_held: bool,
    /// The value, when the field holds it itself.
    own_value: Signal<Option<f64>>,
    /// The text the user typed, shown while the text does not follow the
    /// value.
    typed: Signal<String>,
    /// Whether the text follows the value: false while the user types.
    allows_sync: Signal<bool>,
    field: Option<FieldContext>,
    change: Callback<(Option<f64>, NumberFieldChangeReason)>,
}

impl NumberFieldContext {
    /// The value the field holds, read for the render.
    fn value(self) -> Option<f64> {
        if self.is_held {
            return *self.held.read();
        }
        *self.own_value.read()
    }

    /// The value the field holds, read in a handler.
    fn value_now(self) -> Option<f64> {
        if self.is_held {
            return *self.held.peek();
        }
        *self.own_value.peek()
    }

    fn rules_now(self) -> NumberFieldRules {
        *self.rules.peek()
    }

    fn is_disabled(self) -> bool {
        self.field.is_some_and(FieldContext::is_disabled)
    }

    /// The state the parts show, disabled while the field is or as told.
    fn state(self, is_disabled: bool) -> FieldState {
        control_state_of(self.field, is_disabled)
    }

    /// The text the input shows, read for the render: the value in its
    /// format, or the typed text while the user types.
    fn shown_text(self) -> String {
        let allows_sync = *self.allows_sync.read();
        if !allows_sync {
            return self.typed.read().clone();
        }
        let rules = *self.rules.read();
        let value = self.value();
        rules.text_of(value)
    }

    /// The text the input shows, read in a handler.
    fn shown_text_now(self) -> String {
        let allows_sync = *self.allows_sync.peek();
        if !allows_sync {
            return self.typed.peek().clone();
        }
        let rules = self.rules_now();
        let value = self.value_now();
        rules.text_of(value)
    }

    fn set_allows_sync(self, allows_sync: bool) {
        let mut signal = self.allows_sync;
        let is_same = *signal.peek() == allows_sync;
        if is_same {
            return;
        }
        signal.set(allows_sync);
    }

    fn set_typed(self, text: String) {
        let mut typed = self.typed;
        typed.set(text);
    }

    /// Base UI's `setValue`: keeps `unvalidated` within the bounds and
    /// tells the caller when it changes. The text follows on the next
    /// render unless the user is typing. Whether the change was told.
    fn set_value(
        self,
        unvalidated: Option<f64>,
        reason: NumberFieldChangeReason,
        direction: Option<f64>,
    ) -> bool {
        let value = self.value_now();
        let rules = self.rules_now();
        let is_step = direction.is_some();
        let validated = rules.validated(unvalidated, is_step);
        let allows_sync = *self.allows_sync.peek();
        let changes = is_change(validated, unvalidated, value, reason, allows_sync);
        if changes {
            self.change.call((validated, reason));
            self.keep_own_value(validated);
            self.mark_dirty(validated);
        }
        changes
    }

    /// Base UI's `incrementValue`: steps from `current`, else from the
    /// value, or puts 0 in an empty field.
    fn increment(
        self,
        amount: f64,
        direction: f64,
        current: Option<f64>,
        reason: NumberFieldChangeReason,
    ) -> bool {
        let previous = current.or_else(|| self.value_now());
        let Some(start) = previous else {
            return self.set_value(Some(0.0), reason, None);
        };
        let offset = amount * direction;
        let stepped = start + offset;
        self.set_value(Some(stepped), reason, Some(direction))
    }

    fn keep_own_value(self, value: Option<f64>) {
        if self.is_held {
            return;
        }
        let mut own_value = self.own_value;
        own_value.set(value);
    }

    /// Base UI's `setDirty`: the field is dirty while the value differs
    /// from the one it started with.
    fn mark_dirty(self, value: Option<f64>) {
        let Some(field) = self.field else {
            return;
        };
        let written = attribute_text_of(value);
        let is_dirty = field.is_dirty_value(&written);
        field.set_dirty(is_dirty);
    }

    /// Writes `text` in the input at once, and puts the caret at `caret`
    /// when given.
    fn write_text(self, text: String, caret: Option<usize>) {
        let id = self.id.peek().clone();
        let script = document::eval(WRITE_TEXT);
        let _ = script.send((id, text, caret));
    }

    /// Focuses the input with the caret at the end of its text.
    fn focus_input(self) {
        let id = self.id.peek().clone();
        let script = document::eval(FOCUS_INPUT);
        let _ = script.send(id);
    }

    /// Base UI's stepper `commitValue`: text typed and not yet read is
    /// read before the step.
    fn commit_typed(self, reason: NumberFieldChangeReason) {
        let had_manual_input = !*self.allows_sync.peek();
        let shown = self.shown_text_now();
        self.set_allows_sync(true);
        if !had_manual_input {
            return;
        }
        let rules = self.rules_now();
        let parsed = rules.parse(&shown);
        if parsed.is_some() {
            self.set_value(parsed, reason, None);
        }
    }
}

/// Base UI's `NumberField.Root`: a `<div>` around the field's parts, with
/// the field's state attributes, then the hidden `<input type="number">`
/// that holds the value.
///
/// `value` makes the field show the caller's value, which
/// `on_value_change` keeps; `default_value` gives the value it starts with.
/// `id` goes to the input.
#[component]
pub fn NumberField(
    /// The input's `id`, in place of the one the part makes.
    #[props(into)]
    id: Option<String>,
    /// The value the field shows, held by the caller.
    value: Option<f64>,
    /// The value the field starts with, when the caller does not hold it.
    default_value: Option<f64>,
    /// The lowest value.
    min: Option<f64>,
    /// The highest value.
    max: Option<f64>,
    /// What a step adds.
    #[props(default = 1.0)]
    step: f64,
    /// The locale the value is written in.
    #[props(default)]
    locale: NumberLocale,
    /// How the value is written, as `Intl.NumberFormat` takes it.
    format: Option<NumberFormatOptions>,
    /// Runs with the new value, none when the field empties, and why it
    /// changed.
    on_value_change: Option<EventHandler<(Option<f64>, NumberFieldChangeReason)>>,
    /// The classes of the `<div>`.
    #[props(into)]
    class: Option<String>,
    /// The group, the input and the steppers.
    children: Element,
) -> Element {
    let field = FieldContext::use_around();
    let chosen_id = use_labelable_id(id);
    let rules_props = NumberFieldRules {
        min,
        max,
        step,
        locale,
        format: format.unwrap_or_default(),
    };
    let rules = use_memo(use_reactive((&rules_props,), |(rules,)| rules));
    let id_memo = use_memo(use_reactive((&chosen_id,), |(id,)| id));
    let held = use_memo(use_reactive((&value,), |(value,)| value));
    let is_held = use_hook(|| value.is_some());
    let own_value = use_signal(|| value.or(default_value));
    let typed = use_signal(String::new);
    let allows_sync = use_signal(|| true);
    let change = use_callback(
        move |(next, reason): (Option<f64>, NumberFieldChangeReason)| {
            if let Some(handler) = on_value_change {
                handler.call((next, reason));
            }
        },
    );
    let context = use_context_provider(|| NumberFieldContext {
        rules,
        id: id_memo,
        held,
        is_held,
        own_value,
        typed,
        allows_sync,
        field,
        change,
    });
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let value = context.value();
        let Some(field) = field else {
            return;
        };
        let is_filled = value.is_some();
        field.set_filled(is_filled);
    });
    let is_disabled = context.is_disabled();
    let state = context.state(is_disabled);
    let current = context.value();
    let hidden_value = attribute_text_of(current);
    let min_text = min.map(|bound| attribute_text_of(Some(bound)));
    let max_text = max.map(|bound| attribute_text_of(Some(bound)));
    let step_text = attribute_text_of(Some(step));

    rsx! {
        div {
            class,
            "data-disabled": state.data_disabled(),
            "data-touched": state.data_touched(),
            "data-dirty": state.data_dirty(),
            "data-valid": state.data_valid(),
            "data-invalid": state.data_invalid(),
            "data-filled": state.data_filled(),
            "data-focused": state.data_focused(),
            {children}
        }
        input {
            r#type: "number",
            min: min_text,
            max: max_text,
            step: step_text,
            disabled: is_disabled,
            "aria-hidden": "true",
            tabindex: "-1",
            style: HIDDEN_STYLE,
            value: hidden_value,
            onfocus: move |_| context.focus_input(),
        }
    }
}

/// Base UI's `NumberField.Group`: a `<div role="group">` around the input
/// and its steppers, with the field's state attributes.
#[component]
pub fn NumberFieldGroup(
    /// The classes of the `<div>`.
    #[props(into)]
    class: Option<String>,
    /// The input and the steppers.
    children: Element,
) -> Element {
    let context = use_context::<NumberFieldContext>();
    let is_disabled = context.is_disabled();
    let state = context.state(is_disabled);

    rsx! {
        div {
            role: "group",
            class,
            "data-disabled": state.data_disabled(),
            "data-touched": state.data_touched(),
            "data-dirty": state.data_dirty(),
            "data-valid": state.data_valid(),
            "data-invalid": state.data_invalid(),
            "data-filled": state.data_filled(),
            "data-focused": state.data_focused(),
            {children}
        }
    }
}

/// Base UI's `NumberField.Input`: the text `<input>` that shows the value
/// in its format, reads back what is typed or pasted, and steps the value
/// with the arrows. Inside a `Field`, its label names it. Other attributes
/// reach the `<input>` through `attributes`.
#[component]
pub fn NumberFieldInput(
    /// The classes of the `<input>`.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes, extends = input)] attributes: Vec<Attribute>,
) -> Element {
    let context = use_context::<NumberFieldContext>();
    let labelable = Labelable::use_around();
    let field = context.field;
    let is_disabled = context.is_disabled();
    let state = context.state(is_disabled);
    let labelled_by = labelable.and_then(Labelable::label_id);
    let described_by = labelable.and_then(|labelable| labelable.described_by(None));
    let shown = context.shown_text();
    let id = context.id.read().clone();
    use_drop(move || {
        if let Some(field) = field {
            field.forget_control();
        }
    });
    let mounted = move |_: MountedEvent| {
        let Some(field) = field else {
            return;
        };
        let control_id = context.id.peek().clone();
        let value = context.value_now();
        let starting = attribute_text_of(value);
        field.register_control(control_id, starting);
    };
    let focus = move |_: FocusEvent| {
        let disabled = context.is_disabled();
        if disabled {
            return;
        }
        if let Some(field) = field {
            field.set_focused(true);
        }
    };
    let blur = move |_: FocusEvent| {
        let disabled = context.is_disabled();
        if disabled {
            return;
        }
        if let Some(field) = field {
            field.set_touched(true);
            field.set_focused(false);
        }
        read_on_blur(context);
    };
    let change = move |event: FormEvent| {
        let typed = event.value();
        read_typed(context, typed);
    };
    let key_down = move |event: KeyboardEvent| {
        let disabled = context.is_disabled();
        if disabled {
            return;
        }
        step_on_key(context, &event);
    };
    let paste = move |event: ClipboardEvent| {
        let disabled = context.is_disabled();
        if disabled {
            return;
        }
        read_pasted(context, &event);
    };

    rsx! {
        input {
            id,
            "inputmode": "numeric",
            r#type: "text",
            "autocomplete": OFF,
            "autocorrect": OFF,
            "spellcheck": "false",
            "aria-roledescription": ROLE_DESCRIPTION,
            "aria-invalid": state.aria_invalid(false),
            "aria-labelledby": labelled_by,
            "aria-describedby": described_by,
            disabled: is_disabled,
            "data-disabled": state.data_disabled(),
            "data-touched": state.data_touched(),
            "data-dirty": state.data_dirty(),
            "data-valid": state.data_valid(),
            "data-invalid": state.data_invalid(),
            "data-filled": state.data_filled(),
            "data-focused": state.data_focused(),
            class,
            value: shown,
            onmounted: mounted,
            onfocus: focus,
            onblur: blur,
            oninput: change,
            onkeydown: key_down,
            onpaste: paste,
            ..attributes,
        }
    }
}

/// Base UI's input `onBlur`: the text is read again and written in its
/// format, an empty one clearing the value.
fn read_on_blur(context: NumberFieldContext) {
    let had_manual_input = !*context.allows_sync.peek();
    let shown = context.shown_text_now();
    context.set_allows_sync(true);
    let value = context.value_now();
    let rules = context.rules_now();
    let blur = rules.blur_of(&shown, value, had_manual_input);
    match blur {
        NumberFieldBlur::Clear => {
            context.set_value(None, NumberFieldChangeReason::InputClear, None);
        }
        NumberFieldBlur::Unread => {}
        NumberFieldBlur::Commit(committed) => {
            let differs = value != committed;
            if differs {
                context.set_value(committed, NumberFieldChangeReason::InputBlur, None);
            }
        }
    }
}

/// Base UI's input `onChange`: the typed text stays as it is, and sets the
/// value once it reads as a number; a character no number has is refused.
fn read_typed(context: NumberFieldContext, typed: String) {
    let before = context.shown_text_now();
    context.set_allows_sync(false);
    let is_blank = typed.trim().is_empty();
    if is_blank {
        context.set_typed(typed);
        context.set_value(None, NumberFieldChangeReason::InputClear, None);
        return;
    }
    let rules = context.rules_now();
    let is_typeable = rules.is_typeable(&typed);
    if !is_typeable {
        context.set_typed(before.clone());
        context.write_text(before, None);
        return;
    }
    let parsed = rules.parse(&typed);
    context.set_typed(typed);
    if parsed.is_some() {
        context.set_value(parsed, NumberFieldChangeReason::InputChange, None);
    }
}

/// Base UI's input `onKeyDown`: refuses a key no number takes, steps with
/// the arrows and goes to a bound with Home and End.
fn step_on_key(context: NumberFieldContext, event: &KeyboardEvent) {
    let had_manual_input = !*context.allows_sync.peek();
    let shown = context.shown_text_now();
    let key_text = event.key().to_string();
    let modifiers = event.modifiers();
    let selection = key_selection();
    let key = NumberFieldKey {
        key: &key_text,
        alt: modifiers.alt(),
        ctrl: modifiers.ctrl(),
        meta: modifiers.meta(),
        is_composing: event.is_composing(),
        selection,
    };
    let rules = context.rules_now();
    let action = rules.key_action(&key, &shown);
    let is_passed = action == NumberFieldKeyAction::Pass;
    if is_passed {
        return;
    }
    event.prevent_default();
    event.stop_propagation();
    match action {
        NumberFieldKeyAction::Pass => {}
        NumberFieldKeyAction::Refuse => {}
        NumberFieldKeyAction::Step(direction) => {
            context.set_allows_sync(true);
            let current = typed_value_of(rules, had_manual_input, &shown);
            let amount = rules.step_amount(modifiers.alt(), modifiers.shift());
            let reason = NumberFieldChangeReason::Keyboard;
            context.increment(amount, direction, current, reason);
        }
        NumberFieldKeyAction::Bound(bound) => {
            context.set_allows_sync(true);
            context.set_value(Some(bound), NumberFieldChangeReason::Keyboard, None);
        }
    }
}

/// The value a step starts from: the typed text's while it is not read
/// yet, else none, to step from the value itself.
fn typed_value_of(rules: NumberFieldRules, had_manual_input: bool, shown: &str) -> Option<f64> {
    if !had_manual_input {
        return None;
    }
    rules.parse(shown)
}

/// Base UI's input `onPaste`: the pasted text goes in place of the
/// selection, and sets the value when the whole reads as a number; else
/// nothing is pasted.
#[cfg(target_arch = "wasm32")]
fn read_pasted(context: NumberFieldContext, event: &ClipboardEvent) {
    let Some(page_event) = event.downcast::<web_sys::Event>() else {
        return;
    };
    let Some(pasted) = page::pasted_of(page_event) else {
        return;
    };
    event.prevent_default();
    let selection = page::selection_of(page_event);
    let (start, end) = selection.unwrap_or_default();
    let shown = context.shown_text_now();
    let (next, caret) = ndekoui_core::number_field::pasted_text_of(&shown, start, end, &pasted);
    let rules = context.rules_now();
    let parsed = rules.parse(&next);
    if parsed.is_none() {
        return;
    }
    context.set_allows_sync(false);
    context.set_value(parsed, NumberFieldChangeReason::InputPaste, None);
    context.set_typed(next.clone());
    context.write_text(next, Some(caret));
}

/// Off the page the pasted text cannot be read: the paste goes through as
/// typing.
#[cfg(not(target_arch = "wasm32"))]
fn read_pasted(_context: NumberFieldContext, _event: &ClipboardEvent) {}

/// The focused input's selection, in UTF-16 units: a key goes to it. The
/// page answers at once, before the key is let through or refused.
#[cfg(target_arch = "wasm32")]
fn key_selection() -> Option<(usize, usize)> {
    page::focused_selection()
}

/// Off the page the selection cannot be read at once.
#[cfg(not(target_arch = "wasm32"))]
fn key_selection() -> Option<(usize, usize)> {
    None
}

/// What the browser's own events tell, read by name.
#[cfg(target_arch = "wasm32")]
mod page {
    use js_sys::wasm_bindgen::{JsCast, JsValue};
    use js_sys::{Function, Reflect};

    const PLAIN_TEXT: &str = "text/plain";

    fn property_of(object: &JsValue, name: &str) -> Option<JsValue> {
        let key = JsValue::from_str(name);
        let value = Reflect::get(object, &key).ok()?;
        let is_missing = value.is_undefined();
        let is_null = value.is_null();
        if is_missing || is_null {
            return None;
        }
        Some(value)
    }

    fn selection_in(input: &JsValue) -> Option<(usize, usize)> {
        let start = property_of(input, "selectionStart")?;
        let end = property_of(input, "selectionEnd")?;
        let start = start.as_f64()?;
        let end = end.as_f64()?;
        Some((start as usize, end as usize))
    }

    /// The selection of the input the event went to, in UTF-16 units.
    pub(super) fn selection_of(event: &web_sys::Event) -> Option<(usize, usize)> {
        let target = property_of(event.as_ref(), "target")?;
        selection_in(&target)
    }

    /// The selection of the focused element, in UTF-16 units. Dioxus hands
    /// a key event over as a type this crate cannot read, so the selection
    /// comes from the page itself.
    pub(super) fn focused_selection() -> Option<(usize, usize)> {
        let global = js_sys::global();
        let document = property_of(&global, "document")?;
        let focused = property_of(&document, "activeElement")?;
        selection_in(&focused)
    }

    /// The pasted text, empty when the paste carries none, or none when it
    /// cannot be read.
    pub(super) fn pasted_of(event: &web_sys::Event) -> Option<String> {
        let Some(data) = property_of(event.as_ref(), "clipboardData") else {
            return Some(String::new());
        };
        let get_data = property_of(&data, "getData")?;
        let get_data = get_data.dyn_into::<Function>().ok()?;
        let format = JsValue::from_str(PLAIN_TEXT);
        let text = get_data.call1(&data, &format).ok()?;
        text.as_string()
    }
}

/// Base UI's `usePressAndHold`: a stepper steps once on a press, then, held
/// past a delay, again and again until it is released.
#[derive(Clone, Copy)]
struct Hold {
    repeat: CopyValue<Option<Task>>,
    touch_check: CopyValue<Option<Timer>>,
    is_pressed: CopyValue<bool>,
    moves_after_touch: CopyValue<u32>,
    down_at: CopyValue<(f64, f64)>,
    is_touching_button: CopyValue<bool>,
    ignores_click: CopyValue<bool>,
    /// Whether a pointer pressed the button since its last click: that click
    /// ends the press the hold already stepped for.
    was_pointer_pressed: CopyValue<bool>,
    pointer_type: CopyValue<String>,
    /// Alt and Shift as the press began, which size each step.
    modifiers: CopyValue<(bool, bool)>,
}

impl Hold {
    fn new() -> Self {
        Self {
            repeat: CopyValue::new(None),
            touch_check: CopyValue::new(None),
            is_pressed: CopyValue::new(false),
            moves_after_touch: CopyValue::new(0),
            down_at: CopyValue::new((0.0, 0.0)),
            is_touching_button: CopyValue::new(false),
            ignores_click: CopyValue::new(false),
            was_pointer_pressed: CopyValue::new(false),
            pointer_type: CopyValue::new(String::new()),
            modifiers: CopyValue::new((false, false)),
        }
    }

    /// Stops the repeats and the touch check.
    fn stop(self) {
        let checking = taken(self.touch_check);
        if let Some(timer) = checking {
            timer.clear();
        }
        let repeating = taken(self.repeat);
        if let Some(task) = repeating {
            task.cancel();
        }
        let mut moves = self.moves_after_touch;
        moves.set(0);
    }

    /// Forgets the press, as Base UI does once the stepper turns off.
    fn reset(self) {
        self.set_pressed(false);
        let mut is_touching = self.is_touching_button;
        is_touching.set(false);
        let mut pointer_type = self.pointer_type;
        pointer_type.set(String::new());
        self.stop();
    }

    fn set_pressed(self, is_pressed: bool) {
        let mut pressed = self.is_pressed;
        pressed.set(is_pressed);
    }

    fn set_ignores_click(self, ignores: bool) {
        let mut ignores_click = self.ignores_click;
        ignores_click.set(ignores);
    }

    fn set_touching(self, is_touching: bool) {
        let mut touching = self.is_touching_button;
        touching.set(is_touching);
    }

    fn is_touch_like(self) -> bool {
        let pointer_type = self.pointer_type.peek();
        is_touch_like(&pointer_type)
    }

    /// Steps once, then, past the start delay, on every tick until a step
    /// changes nothing or the press ends.
    fn start(self, tick: impl Fn() -> bool + Copy + 'static) {
        self.stop();
        self.wait_for_release();
        let has_stepped = tick();
        if !has_stepped {
            self.stop();
            return;
        }
        let repeating = spawn(async move {
            wait_ms(START_DELAY_MS).await;
            let mut ticker = Ticker::every_ms(TICK_DELAY_MS);
            while ticker.next().await {
                let has_stepped = tick();
                if !has_stepped {
                    break;
                }
            }
        });
        let mut repeat = self.repeat;
        repeat.set(Some(repeating));
    }

    /// Ends the press once the pointer is released anywhere on the page.
    fn wait_for_release(self) {
        spawn(async move {
            let mut script = document::eval(WAIT_FOR_RELEASE);
            let _ = script.recv::<bool>().await;
            self.set_pressed(false);
            self.stop();
        });
    }

    /// The touch check took its turn: it no longer needs stopping.
    fn forget_touch_check(self) {
        let mut touch_check = self.touch_check;
        touch_check.set(None);
    }
}

/// What a cell holds, which it gives up, or none once the cell is gone.
fn taken<T: 'static>(cell: CopyValue<Option<T>>) -> Option<T> {
    let mut cell = cell;
    let Ok(mut current) = cell.try_write() else {
        return None;
    };
    current.take()
}

fn is_touch_like(pointer_type: &str) -> bool {
    let is_touch = pointer_type == TOUCH;
    let is_pen = pointer_type == PEN;
    is_touch || is_pen
}

fn press_reason_of(direction: f64) -> NumberFieldChangeReason {
    let is_up = direction > 0.0;
    if is_up {
        return NumberFieldChangeReason::IncrementPress;
    }
    NumberFieldChangeReason::DecrementPress
}

fn default_label_of(direction: f64) -> &'static str {
    let is_up = direction > 0.0;
    if is_up {
        return INCREASE;
    }
    DECREASE
}

/// Base UI's `NumberField.Increment`: a `<button>` that steps the value
/// up, once on a press and repeatedly while held. It is left out of the
/// tab order, as the arrows step from the input, and turns off at the
/// highest value. `aria_label` names it, "Increase" by default.
#[component]
pub fn NumberFieldIncrement(
    /// The button's name.
    #[props(into)]
    aria_label: Option<String>,
    /// The classes of the `<button>`.
    #[props(into)]
    class: Option<String>,
    /// The button's content, such as an icon.
    children: Element,
) -> Element {
    stepper(1.0, aria_label, class, children)
}

/// Base UI's `NumberField.Decrement`: a `<button>` that steps the value
/// down, once on a press and repeatedly while held. It is left out of the
/// tab order, as the arrows step from the input, and turns off at the
/// lowest value. `aria_label` names it, "Decrease" by default.
#[component]
pub fn NumberFieldDecrement(
    /// The button's name.
    #[props(into)]
    aria_label: Option<String>,
    /// The classes of the `<button>`.
    #[props(into)]
    class: Option<String>,
    /// The button's content, such as an icon.
    children: Element,
) -> Element {
    stepper(-1.0, aria_label, class, children)
}

/// A stepper in `direction`: Base UI's `useNumberFieldStepperButton`.
fn stepper(
    direction: f64,
    aria_label: Option<String>,
    class: Option<String>,
    children: Element,
) -> Element {
    let context = use_context::<NumberFieldContext>();
    let hold = use_hook(Hold::new);
    let is_disabled_now = move || {
        let value = context.value_now();
        let rules = context.rules_now();
        let is_at_bound = rules.is_at_bound(value, direction);
        let disabled = context.is_disabled();
        disabled || is_at_bound
    };
    let value = context.value();
    let rules = *context.rules.read();
    let is_at_bound = rules.is_at_bound(value, direction);
    let field_disabled = context.is_disabled();
    let is_disabled = field_disabled || is_at_bound;
    let state = context.state(is_disabled);
    let reason = press_reason_of(direction);
    let default_label = default_label_of(direction);
    let label = aria_label.unwrap_or_else(|| default_label.to_string());
    let controls = context.id.read().clone();
    // Effects run once the page has the render, and never on the server.
    use_effect(use_reactive((&is_disabled,), move |(is_disabled,)| {
        if is_disabled {
            hold.reset();
        }
    }));
    let tick = move || {
        let (alt, shift) = *hold.modifiers.peek();
        let rules = context.rules_now();
        let amount = rules.step_amount(alt, shift);
        context.increment(amount, direction, None, reason)
    };
    let pointer_down = move |event: PointerEvent| {
        let mut was_pointer_pressed = hold.was_pointer_pressed;
        was_pointer_pressed.set(true);
        let disabled = is_disabled_now();
        if disabled {
            event.prevent_default();
            return;
        }
        let is_primary = event.trigger_button() == Some(MouseButton::Primary);
        if !is_primary {
            return;
        }
        context.commit_typed(reason);
        let pointer_type = event.pointer_type();
        let is_touch = is_touch_like(&pointer_type);
        if !is_touch {
            context.focus_input();
        }
        let modifiers = event.modifiers();
        let mut held_modifiers = hold.modifiers;
        held_modifiers.set((modifiers.alt(), modifiers.shift()));
        let mut held_pointer_type = hold.pointer_type;
        held_pointer_type.set(pointer_type);
        hold.set_ignores_click(false);
        hold.set_pressed(true);
        let point = event.client_coordinates();
        let mut down_at = hold.down_at;
        down_at.set((point.x, point.y));
        if !is_touch {
            event.prevent_default();
            hold.start(tick);
            return;
        }
        let check = start_timeout(
            move || {
                hold.forget_touch_check();
                let mut moves_after_touch = hold.moves_after_touch;
                let moves = *moves_after_touch.peek();
                moves_after_touch.set(0);
                let is_still_pressed = *hold.is_pressed.peek();
                let is_hold = moves < MAX_POINTER_MOVES_AFTER_TOUCH;
                let starts = is_still_pressed && is_hold;
                if starts {
                    hold.start(tick);
                    hold.set_ignores_click(true);
                    return;
                }
                hold.set_ignores_click(false);
                hold.stop();
            },
            TOUCH_TIMEOUT_MS,
        );
        let mut touch_check = hold.touch_check;
        touch_check.set(Some(check));
    };
    let pointer_up = move |event: PointerEvent| {
        let pointer_type = event.pointer_type();
        let is_touch = is_touch_like(&pointer_type);
        if is_touch {
            hold.set_pressed(false);
        }
    };
    let pointer_move = move |event: PointerEvent| {
        let disabled = is_disabled_now();
        let pointer_type = event.pointer_type();
        let is_touch = is_touch_like(&pointer_type);
        let is_pressed = *hold.is_pressed.peek();
        let follows = !disabled && is_touch && is_pressed;
        if !follows {
            return;
        }
        let mut moves_after_touch = hold.moves_after_touch;
        let moves = *moves_after_touch.peek();
        moves_after_touch.set(moves + 1);
        let (x, y) = *hold.down_at.peek();
        let point = event.client_coordinates();
        let dx = x - point.x;
        let dy = y - point.y;
        let distance_squared = dx * dx + dy * dy;
        let scroll_squared = SCROLL_DISTANCE * SCROLL_DISTANCE;
        let is_scroll = distance_squared > scroll_squared;
        if is_scroll {
            hold.stop();
        }
    };
    let mouse_enter = move |event: MouseEvent| {
        let disabled = is_disabled_now();
        let is_pressed = *hold.is_pressed.peek();
        let is_touching = *hold.is_touching_button.peek();
        let is_touch = hold.is_touch_like();
        let ignores = [disabled, !is_pressed, is_touching, is_touch];
        let is_ignored = ignores.contains(&true);
        if is_ignored {
            return;
        }
        let modifiers = event.modifiers();
        let mut held_modifiers = hold.modifiers;
        held_modifiers.set((modifiers.alt(), modifiers.shift()));
        hold.start(tick);
    };
    let release_button = move || {
        let is_touching = *hold.is_touching_button.peek();
        if is_touching {
            return;
        }
        hold.stop();
    };
    let click = move |event: MouseEvent| {
        let disabled = is_disabled_now();
        if disabled {
            event.prevent_default();
            return;
        }
        let skips = skips_click(hold);
        if skips {
            return;
        }
        context.commit_typed(reason);
        let modifiers = event.modifiers();
        let rules = context.rules_now();
        let amount = rules.step_amount(modifiers.alt(), modifiers.shift());
        context.increment(amount, direction, None, reason);
    };
    let aria_disabled = is_disabled.to_string();

    rsx! {
        button {
            r#type: "button",
            tabindex: "-1",
            "aria-disabled": aria_disabled,
            "aria-label": label,
            "aria-controls": controls,
            style: STEPPER_STYLE,
            "data-disabled": state.data_disabled(),
            "data-touched": state.data_touched(),
            "data-dirty": state.data_dirty(),
            "data-valid": state.data_valid(),
            "data-invalid": state.data_invalid(),
            "data-filled": state.data_filled(),
            "data-focused": state.data_focused(),
            class,
            ontouchstart: move |_| hold.set_touching(true),
            ontouchend: move |_| hold.set_touching(false),
            onpointerdown: pointer_down,
            onpointerup: pointer_up,
            onpointermove: pointer_move,
            onmouseenter: mouse_enter,
            onmouseleave: move |_| release_button(),
            onmouseup: move |_| release_button(),
            onclick: click,
            {children}
        }
    }
}

/// Whether a click is the end of a press the hold already stepped for: a
/// touch that held, or a click a pointer pressed for. A click from the
/// keyboard or a screen reader comes with no press, and steps, as Base UI
/// tells it by its click count of 0.
fn skips_click(hold: Hold) -> bool {
    let mut was_pointer_pressed = hold.was_pointer_pressed;
    let was_pressed = *was_pointer_pressed.peek();
    was_pointer_pressed.set(false);
    let is_touch = hold.is_touch_like();
    if is_touch {
        return *hold.ignores_click.peek();
    }
    was_pressed
}

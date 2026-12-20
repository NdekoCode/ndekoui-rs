//! The headless number field: Base UI's `NumberField.Root`, `Group`,
//! `Input`, `Increment` and `Decrement`, for Leptos.
//!
//! ```ignore
//! use ndekoui_leptos::number_field::{
//!     NumberField, NumberFieldDecrement, NumberFieldGroup, NumberFieldIncrement,
//!     NumberFieldInput,
//! };
//!
//! view! {
//!     <NumberField default_value=2048.0 min=0.0>
//!         <NumberFieldGroup>
//!             <NumberFieldDecrement aria_label="Decrease storage">"−"</NumberFieldDecrement>
//!             <NumberFieldInput />
//!             <NumberFieldIncrement aria_label="Increase storage">"+"</NumberFieldIncrement>
//!         </NumberFieldGroup>
//!     </NumberField>
//! }
//! ```
//!
//! The input shows the value in its format and reads back what is typed
//! or pasted, refusing what no number has. The arrows step it, Shift by
//! ten and Alt by a tenth, Home and End go to the bounds, and leaving the
//! input writes the value again in its format. A stepper steps once on a
//! press and again and again while it is held, and turns off at its bound.
//! A hidden `<input type="number">` after the root holds the value for a
//! form. Inside a `Field`, the input is the field's control.

use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::tachys::html::attribute::custom::custom_attribute;
use ndekoui_core::field::FieldState;
pub use ndekoui_core::number_field::NumberFieldChangeReason;
use ndekoui_core::number_field::{
    NumberFieldBlur, NumberFieldKey, NumberFieldKeyAction, NumberFieldRules, attribute_text_of,
    is_change, pasted_text_of,
};
use ndekoui_core::number_format::{NumberFormatOptions, NumberLocale};
use web_sys::{Event, EventTarget};

use crate::effect::{Timer, start_interval, start_timeout};
use crate::field::{FieldContext, control_state_of};
use crate::labelable::{Labelable, use_labelable_id};
use crate::listener::{BUBBLE, Listener, listen_once};
use crate::spread::SpreadProof;

/// Base UI's `visuallyHidden`, for the hidden input of a field without a
/// name.
const HIDDEN_STYLE: &str = "clip-path:inset(50%);overflow:hidden;white-space:nowrap;border:0;padding:0;width:1px;height:1px;margin:0;position:fixed;top:0;left:0";
const STEPPER_STYLE: &str = "-webkit-user-select:none;user-select:none";
const ROLE_DESCRIPTION: &str = "Number field";
const AUTOCORRECT: &str = "autocorrect";
const OFF: &str = "off";
const PLAIN_TEXT: &str = "text/plain";
const INCREASE: &str = "Increase";
const DECREASE: &str = "Decrease";
/// The `which` of a key an input method composes.
const COMPOSING_WHICH: u32 = 229;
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

/// What the root tells its parts.
#[derive(Clone, Copy)]
struct NumberFieldContext {
    rules: NumberFieldRules,
    /// The input's id, which the steppers' `aria-controls` names.
    id: Signal<String>,
    /// The caller's value, when it holds it.
    held: MaybeProp<f64>,
    is_held: bool,
    /// The value, when the field holds it itself.
    own_value: RwSignal<Option<f64>>,
    /// The text the input shows.
    text: RwSignal<String>,
    /// Whether the text follows the value: false while the user types.
    allows_sync: StoredValue<bool>,
    is_disabled: Signal<bool>,
    field: Option<FieldContext>,
    input: StoredValue<NodeRef<html::Input>>,
    on_value_change: Option<Callback<(Option<f64>, NumberFieldChangeReason)>>,
}

impl NumberFieldContext {
    fn around() -> Self {
        expect_context::<Self>()
    }

    /// The value the field holds now.
    fn value(self) -> Option<f64> {
        if self.is_held {
            return self.held.get();
        }
        self.own_value.get()
    }

    fn value_untracked(self) -> Option<f64> {
        untrack(move || self.value())
    }

    /// The state the parts show, disabled while the field is or as told.
    fn state(self, is_disabled: bool) -> FieldState {
        control_state_of(self.field, is_disabled)
    }

    /// Base UI's `setValue`: keeps `unvalidated` within the bounds, tells
    /// the caller when it changes, and writes the text again unless the
    /// user is typing. Whether the change was told.
    fn set_value(
        self,
        unvalidated: Option<f64>,
        reason: NumberFieldChangeReason,
        direction: Option<f64>,
    ) -> bool {
        let value = self.value_untracked();
        let is_step = direction.is_some();
        let validated = self.rules.validated(unvalidated, is_step);
        let allows_sync = self.allows_sync.get_value();
        let changes = is_change(validated, unvalidated, value, reason, allows_sync);
        if changes {
            self.announce(validated, reason);
            self.keep_own_value(validated);
            self.mark_dirty(validated);
        }
        self.sync_text();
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
        let previous = current.or_else(|| self.value_untracked());
        let Some(start) = previous else {
            return self.set_value(Some(0.0), reason, None);
        };
        let offset = amount * direction;
        let stepped = start + offset;
        self.set_value(Some(stepped), reason, Some(direction))
    }

    fn announce(self, value: Option<f64>, reason: NumberFieldChangeReason) {
        let Some(callback) = self.on_value_change else {
            return;
        };
        callback.run((value, reason));
    }

    fn keep_own_value(self, value: Option<f64>) {
        if self.is_held {
            return;
        }
        self.own_value.set(value);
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

    /// Writes the value in its format, unless the user is typing.
    fn sync_text(self) {
        let allows_sync = self.allows_sync.get_value();
        if !allows_sync {
            return;
        }
        let value = self.value_untracked();
        let shown = self.rules.text_of(value);
        self.text.set(shown);
    }

    /// Puts the field's text back in the input, after a refused change.
    fn restore_text(self) {
        let node = self.input.get_value();
        let Some(input) = node.get_untracked() else {
            return;
        };
        let shown = self.text.get_untracked();
        input.set_value(&shown);
    }

    /// Focuses the input with the caret at the end of its text.
    fn focus_input(self) {
        let node = self.input.get_value();
        let Some(input) = node.get_untracked() else {
            return;
        };
        let shown = input.value();
        let length = shown.encode_utf16().count();
        let Ok(end) = u32::try_from(length) else {
            return;
        };
        let _ = input.set_selection_range(end, end);
        let _ = input.focus();
    }

    /// Base UI's stepper `commitValue`: text typed and not yet read is
    /// read before the step.
    fn commit_typed(self, reason: NumberFieldChangeReason) {
        let had_manual_input = !self.allows_sync.get_value();
        self.allows_sync.set_value(true);
        if !had_manual_input {
            return;
        }
        let shown = self.text.get_untracked();
        let parsed = self.rules.parse(&shown);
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
    #[prop(into, optional)]
    id: MaybeProp<String>,
    /// The value the field shows, held by the caller.
    #[prop(into, optional)]
    value: MaybeProp<f64>,
    /// The value the field starts with, when the caller does not hold it.
    #[prop(optional)]
    default_value: Option<f64>,
    /// The lowest value.
    #[prop(optional)]
    min: Option<f64>,
    /// The highest value.
    #[prop(optional)]
    max: Option<f64>,
    /// What a step adds.
    #[prop(default = 1.0)]
    step: f64,
    /// The locale the value is written in.
    #[prop(optional)]
    locale: NumberLocale,
    /// How the value is written, as `Intl.NumberFormat` takes it.
    #[prop(optional)]
    format: Option<NumberFormatOptions>,
    /// Runs with the new value, none when the field empties, and why it
    /// changed.
    #[prop(into, optional)]
    on_value_change: Option<Callback<(Option<f64>, NumberFieldChangeReason)>>,
    /// The classes of the `<div>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The group, the input and the steppers.
    children: Children,
) -> impl IntoView {
    let field = FieldContext::around();
    let chosen_id = use_labelable_id(id);
    let rules = NumberFieldRules {
        min,
        max,
        step,
        locale,
        format: format.unwrap_or_default(),
    };
    let held_start = value.get_untracked();
    let is_held = held_start.is_some();
    let starting_value = held_start.or(default_value);
    let starting_text = rules.text_of(starting_value);
    let is_disabled = Signal::derive(move || field.is_some_and(FieldContext::is_disabled));
    let context = NumberFieldContext {
        rules,
        id: chosen_id,
        held: value,
        is_held,
        own_value: RwSignal::new(starting_value),
        text: RwSignal::new(starting_text),
        allows_sync: StoredValue::new(true),
        is_disabled,
        field,
        input: StoredValue::new(NodeRef::new()),
        on_value_change,
    };
    // A value the caller changes is written again, as Base UI's layout
    // effect writes it after each render.
    Effect::new(move |_| {
        let _ = context.value();
        untrack(move || context.sync_text());
    });
    let hidden_node = NodeRef::<html::Input>::new();
    if let Some(field) = field {
        join_field(field, context, hidden_node);
    }
    let state = Signal::derive(move || context.state(is_disabled.get()));
    let starting_hidden = attribute_text_of(starting_value);
    let hidden_value = move || attribute_text_of(context.value());
    let min_text = min.map(|bound| attribute_text_of(Some(bound)));
    let max_text = max.map(|bound| attribute_text_of(Some(bound)));
    let step_text = attribute_text_of(Some(step));
    let hidden_focus = move |_: ev::FocusEvent| context.focus_input();
    let hidden = SpreadProof(view! {
        <input
            node_ref=hidden_node
            type="number"
            min=min_text
            max=max_text
            step=step_text
            disabled=move || is_disabled.get()
            aria-hidden="true"
            tabindex="-1"
            style=HIDDEN_STYLE
            value=starting_hidden
            prop:value=hidden_value
            on:focus=hidden_focus
        />
    });

    view! {
        <div
            // A plain attribute: `class=` writes an empty one without a class.
            {..custom_attribute("class", move || class.get())}
            data-disabled=move || state.get().data_disabled()
            data-touched=move || state.get().data_touched()
            data-dirty=move || state.get().data_dirty()
            data-valid=move || state.get().data_valid()
            data-invalid=move || state.get().data_invalid()
            data-filled=move || state.get().data_filled()
            data-focused=move || state.get().data_focused()
        >
            <Provider value=context>{children()}</Provider>
        </div>
        {hidden}
    }
}

/// Makes the hidden input the field's control, whose starting value tells
/// when the field turns dirty, and keeps the field's filled state.
fn join_field(field: FieldContext, context: NumberFieldContext, hidden: NodeRef<html::Input>) {
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let Some(input) = hidden.get() else {
            return;
        };
        field.register_control(input);
    });
    Effect::new(move |_| {
        let value = context.value();
        let is_filled = value.is_some();
        field.set_filled(is_filled);
    });
    on_cleanup(move || field.forget_control());
}

/// Base UI's `NumberField.Group`: a `<div role="group">` around the input
/// and its steppers, with the field's state attributes.
#[component]
pub fn NumberFieldGroup(
    /// The classes of the `<div>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The input and the steppers.
    children: Children,
) -> impl IntoView {
    let context = NumberFieldContext::around();
    let is_disabled = context.is_disabled;
    let state = Signal::derive(move || context.state(is_disabled.get()));

    view! {
        <div
            role="group"
            class=move || class.get()
            data-disabled=move || state.get().data_disabled()
            data-touched=move || state.get().data_touched()
            data-dirty=move || state.get().data_dirty()
            data-valid=move || state.get().data_valid()
            data-invalid=move || state.get().data_invalid()
            data-filled=move || state.get().data_filled()
            data-focused=move || state.get().data_focused()
        >
            {children()}
        </div>
    }
}

/// Base UI's `NumberField.Input`: the text `<input>` that shows the value
/// in its format, reads back what is typed or pasted, and steps the value
/// with the arrows. Inside a `Field`, its label names it.
#[component]
pub fn NumberFieldInput(
    /// The classes of the `<input>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The element's reference, for a caller that reaches the `<input>`.
    #[prop(optional)]
    node_ref: Option<NodeRef<html::Input>>,
) -> impl IntoView {
    let context = NumberFieldContext::around();
    let field = context.field;
    let labelable = Labelable::around();
    let node = node_ref.unwrap_or_default();
    context.input.set_value(node);
    let is_disabled = context.is_disabled;
    let state = Signal::derive(move || context.state(is_disabled.get()));
    let labelled_by = move || labelable.and_then(Labelable::label_id);
    let described_by = move || labelable.and_then(|labelable| labelable.described_by(None));
    let starting_text = context.text.get_untracked();
    let focus = move |_: ev::FocusEvent| {
        let disabled = is_disabled.get_untracked();
        if disabled {
            return;
        }
        if let Some(field) = field {
            field.set_focused(true);
        }
    };
    let blur = move |_: ev::FocusEvent| {
        let disabled = is_disabled.get_untracked();
        if disabled {
            return;
        }
        if let Some(field) = field {
            field.set_touched(true);
            field.set_focused(false);
        }
        read_on_blur(context);
    };
    let change = move |event: ev::Event| {
        let typed = event_target_value(&event);
        read_typed(context, typed);
    };
    let key_down = move |event: ev::KeyboardEvent| {
        let disabled = is_disabled.get_untracked();
        if disabled {
            return;
        }
        step_on_key(context, node, &event);
    };
    let paste = move |event: ev::ClipboardEvent| {
        let disabled = is_disabled.get_untracked();
        if disabled {
            return;
        }
        read_pasted(context, node, &event);
    };

    // Leptos holds at most 26 attributes on one element, counting the ones
    // a caller spreads on it, so the state attributes go in a group.
    let state_attributes = (
        custom_attribute("data-disabled", move || state.get().data_disabled()),
        custom_attribute("data-touched", move || state.get().data_touched()),
        custom_attribute("data-dirty", move || state.get().data_dirty()),
        custom_attribute("data-valid", move || state.get().data_valid()),
        custom_attribute("data-invalid", move || state.get().data_invalid()),
        custom_attribute("data-filled", move || state.get().data_filled()),
        custom_attribute("data-focused", move || state.get().data_focused()),
    );

    view! {
        <input
            {..custom_attribute(AUTOCORRECT, OFF)}
            node_ref=node
            id=move || context.id.get()
            inputmode="numeric"
            type="text"
            autocomplete=OFF
            spellcheck="false"
            aria-roledescription=ROLE_DESCRIPTION
            aria-invalid=move || state.get().aria_invalid(false)
            aria-labelledby=labelled_by
            aria-describedby=described_by
            disabled=move || is_disabled.get()
            {..state_attributes}
            class=move || class.get()
            value=starting_text
            prop:value=move || context.text.get()
            on:focus=focus
            on:blur=blur
            on:input=change
            on:keydown=key_down
            on:paste=paste
        />
    }
}

/// Base UI's input `onBlur`: the text is read again and written in its
/// format, an empty one clearing the value.
fn read_on_blur(context: NumberFieldContext) {
    let had_manual_input = !context.allows_sync.get_value();
    context.allows_sync.set_value(true);
    let shown = context.text.get_untracked();
    let value = context.value_untracked();
    let blur = context.rules.blur_of(&shown, value, had_manual_input);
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
            context.sync_text();
        }
    }
}

/// Base UI's input `onChange`: the typed text stays as it is, and sets the
/// value once it reads as a number; a character no number has is refused.
fn read_typed(context: NumberFieldContext, typed: String) {
    context.allows_sync.set_value(false);
    let is_blank = typed.trim().is_empty();
    if is_blank {
        context.text.set(typed);
        context.set_value(None, NumberFieldChangeReason::InputClear, None);
        return;
    }
    let is_typeable = context.rules.is_typeable(&typed);
    if !is_typeable {
        context.restore_text();
        return;
    }
    let parsed = context.rules.parse(&typed);
    context.text.set(typed);
    if parsed.is_some() {
        context.set_value(parsed, NumberFieldChangeReason::InputChange, None);
    }
}

/// Base UI's input `onKeyDown`: refuses a key no number takes, steps with
/// the arrows and goes to a bound with Home and End.
fn step_on_key(context: NumberFieldContext, node: NodeRef<html::Input>, event: &ev::KeyboardEvent) {
    let had_manual_input = !context.allows_sync.get_value();
    let shown = context.text.get_untracked();
    let key_text = event.key();
    let selection = selection_of(node);
    let which = event.which();
    let key = NumberFieldKey {
        key: &key_text,
        alt: event.alt_key(),
        ctrl: event.ctrl_key(),
        meta: event.meta_key(),
        is_composing: which == COMPOSING_WHICH,
        selection,
    };
    let action = context.rules.key_action(&key, &shown);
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
            context.allows_sync.set_value(true);
            let current = typed_value_of(context, had_manual_input, &shown);
            let amount = context
                .rules
                .step_amount(event.alt_key(), event.shift_key());
            let reason = NumberFieldChangeReason::Keyboard;
            context.increment(amount, direction, current, reason);
        }
        NumberFieldKeyAction::Bound(bound) => {
            context.allows_sync.set_value(true);
            context.set_value(Some(bound), NumberFieldChangeReason::Keyboard, None);
        }
    }
}

/// The value a step starts from: the typed text's while it is not read
/// yet, else none, to step from the value itself.
fn typed_value_of(context: NumberFieldContext, had_manual_input: bool, shown: &str) -> Option<f64> {
    if !had_manual_input {
        return None;
    }
    context.rules.parse(shown)
}

/// The input's selection, in UTF-16 units.
fn selection_of(node: NodeRef<html::Input>) -> Option<(usize, usize)> {
    let input = node.get_untracked()?;
    let start = input.selection_start().ok().flatten()?;
    let end = input.selection_end().ok().flatten()?;
    let start = usize::try_from(start).ok()?;
    let end = usize::try_from(end).ok()?;
    Some((start, end))
}

/// The pasted text, empty when the paste carries none, or none when it
/// cannot be read.
fn pasted_of(event: &ev::ClipboardEvent) -> Option<String> {
    let Some(data) = event.clipboard_data() else {
        return Some(String::new());
    };
    data.get_data(PLAIN_TEXT).ok()
}

/// Base UI's input `onPaste`: the pasted text goes in place of the
/// selection, and sets the value when the whole reads as a number; else
/// nothing is pasted.
fn read_pasted(
    context: NumberFieldContext,
    node: NodeRef<html::Input>,
    event: &ev::ClipboardEvent,
) {
    let Some(pasted) = pasted_of(event) else {
        return;
    };
    event.prevent_default();
    let Some(input) = node.get_untracked() else {
        return;
    };
    let selection = selection_of(node);
    let (start, end) = selection.unwrap_or_default();
    let shown = context.text.get_untracked();
    let (next, caret) = pasted_text_of(&shown, start, end, &pasted);
    let parsed = context.rules.parse(&next);
    if parsed.is_none() {
        return;
    }
    context.allows_sync.set_value(false);
    context.set_value(parsed, NumberFieldChangeReason::InputPaste, None);
    input.set_value(&next);
    context.text.set(next);
    let Ok(caret) = u32::try_from(caret) else {
        return;
    };
    let _ = input.set_selection_range(caret, caret);
}

/// Base UI's `usePressAndHold`: a stepper steps once on a press, then, held
/// past a delay, again and again until it is released.
#[derive(Clone, Copy)]
struct Hold {
    start_timer: StoredValue<Option<Timer>>,
    tick_timer: StoredValue<Option<Timer>>,
    touch_check: StoredValue<Option<Timer>>,
    is_pressed: StoredValue<bool>,
    moves_after_touch: StoredValue<u32>,
    down_at: StoredValue<(f64, f64)>,
    is_touching_button: StoredValue<bool>,
    ignores_click: StoredValue<bool>,
    pointer_type: StoredValue<String>,
    context_menu: StoredValue<Option<Listener>, LocalStorage>,
}

impl Hold {
    fn new() -> Self {
        Self {
            start_timer: StoredValue::new(None),
            tick_timer: StoredValue::new(None),
            touch_check: StoredValue::new(None),
            is_pressed: StoredValue::new(false),
            moves_after_touch: StoredValue::new(0),
            down_at: StoredValue::new((0.0, 0.0)),
            is_touching_button: StoredValue::new(false),
            ignores_click: StoredValue::new(false),
            pointer_type: StoredValue::new(String::new()),
            context_menu: StoredValue::new_local(None),
        }
    }

    /// Stops the repeats and the touch check, and lets the context menu
    /// show again.
    fn stop(self) {
        clear_timer(self.touch_check);
        clear_timer(self.start_timer);
        clear_timer(self.tick_timer);
        let _ = self.context_menu.try_set_value(None);
        let _ = self.moves_after_touch.try_set_value(0);
    }

    /// Forgets the press, as Base UI does once the stepper turns off.
    fn reset(self) {
        let _ = self.is_pressed.try_set_value(false);
        let _ = self.is_touching_button.try_set_value(false);
        let _ = self.pointer_type.try_set_value(String::new());
        self.stop();
    }

    fn is_touch_like(self) -> bool {
        let pointer_type = self.pointer_type.try_get_value();
        let pointer_type = pointer_type.unwrap_or_default();
        is_touch_like(&pointer_type)
    }

    /// Steps once, then, past the start delay, on every tick until a step
    /// changes nothing or the press ends.
    fn start(self, tick: impl Fn() -> bool + Copy + 'static) {
        self.stop();
        let window = window();
        let target: &EventTarget = window.as_ref();
        let blocker = Listener::new(target, "contextmenu", BUBBLE, |event: Event| {
            event.prevent_default();
        });
        self.context_menu.set_value(Some(blocker));
        listen_once(target, "pointerup", move |_| {
            let _ = self.is_pressed.try_set_value(false);
            self.stop();
        });
        let has_stepped = tick();
        if !has_stepped {
            self.stop();
            return;
        }
        let start_timer = start_timeout(
            move || {
                let tick_timer = start_interval(
                    move || {
                        let has_stepped = tick();
                        if !has_stepped {
                            self.stop();
                        }
                    },
                    TICK_DELAY_MS,
                );
                let _ = self.tick_timer.try_set_value(Some(tick_timer));
            },
            START_DELAY_MS,
        );
        self.start_timer.set_value(Some(start_timer));
    }
}

fn clear_timer(timer: StoredValue<Option<Timer>>) {
    let taken = timer.try_update_value(Option::take);
    let Some(Some(handle)) = taken else {
        return;
    };
    handle.clear();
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
    #[prop(into, optional)]
    aria_label: MaybeProp<String>,
    /// The classes of the `<button>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The button's content, such as an icon.
    children: Children,
) -> impl IntoView {
    stepper(1.0, aria_label, class, children)
}

/// Base UI's `NumberField.Decrement`: a `<button>` that steps the value
/// down, once on a press and repeatedly while held. It is left out of the
/// tab order, as the arrows step from the input, and turns off at the
/// lowest value. `aria_label` names it, "Decrease" by default.
#[component]
pub fn NumberFieldDecrement(
    /// The button's name.
    #[prop(into, optional)]
    aria_label: MaybeProp<String>,
    /// The classes of the `<button>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The button's content, such as an icon.
    children: Children,
) -> impl IntoView {
    stepper(-1.0, aria_label, class, children)
}

/// A stepper in `direction`: Base UI's `useNumberFieldStepperButton`.
fn stepper(
    direction: f64,
    aria_label: MaybeProp<String>,
    class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let context = NumberFieldContext::around();
    let field_disabled = context.is_disabled;
    let is_disabled = Signal::derive(move || {
        let value = context.value();
        let is_at_bound = context.rules.is_at_bound(value, direction);
        let disabled = field_disabled.get();
        disabled || is_at_bound
    });
    let state = Signal::derive(move || context.state(is_disabled.get()));
    let reason = press_reason_of(direction);
    let default_label = default_label_of(direction);
    let label = move || {
        let given = aria_label.get();
        given.unwrap_or_else(|| default_label.to_string())
    };
    let hold = Hold::new();
    // Effects run after mount, and never on the server.
    Effect::new(move |_| {
        let disabled = is_disabled.get();
        if disabled {
            hold.reset();
        }
    });
    on_cleanup(move || hold.stop());
    let alt = StoredValue::new(false);
    let shift = StoredValue::new(false);
    let tick = move || {
        let amount = context
            .rules
            .step_amount(alt.get_value(), shift.get_value());
        context.increment(amount, direction, None, reason)
    };
    let pointer_down = move |event: ev::PointerEvent| {
        let disabled = is_disabled.get_untracked();
        if disabled {
            event.prevent_default();
            return;
        }
        let is_primary = event.button() == 0;
        let is_handled = event.default_prevented();
        if !is_primary || is_handled {
            return;
        }
        context.commit_typed(reason);
        let pointer_type = event.pointer_type();
        let is_touch = is_touch_like(&pointer_type);
        if !is_touch {
            context.focus_input();
        }
        alt.set_value(event.alt_key());
        shift.set_value(event.shift_key());
        hold.pointer_type.set_value(pointer_type);
        hold.ignores_click.set_value(false);
        hold.is_pressed.set_value(true);
        let x = f64::from(event.client_x());
        let y = f64::from(event.client_y());
        hold.down_at.set_value((x, y));
        if !is_touch {
            event.prevent_default();
            hold.start(tick);
            return;
        }
        let check = start_timeout(
            move || {
                let moves = hold.moves_after_touch.try_get_value().unwrap_or_default();
                let _ = hold.moves_after_touch.try_set_value(0);
                let is_still_pressed = hold.is_pressed.try_get_value().unwrap_or(false);
                let is_hold = moves < MAX_POINTER_MOVES_AFTER_TOUCH;
                let starts = is_still_pressed && is_hold;
                if starts {
                    hold.start(tick);
                    let _ = hold.ignores_click.try_set_value(true);
                    return;
                }
                let _ = hold.ignores_click.try_set_value(false);
                hold.stop();
            },
            TOUCH_TIMEOUT_MS,
        );
        hold.touch_check.set_value(Some(check));
    };
    let pointer_up = move |event: ev::PointerEvent| {
        let pointer_type = event.pointer_type();
        let is_touch = is_touch_like(&pointer_type);
        if is_touch {
            hold.is_pressed.set_value(false);
        }
    };
    let pointer_move = move |event: ev::PointerEvent| {
        let disabled = is_disabled.get_untracked();
        let pointer_type = event.pointer_type();
        let is_touch = is_touch_like(&pointer_type);
        let is_pressed = hold.is_pressed.get_value();
        let follows = !disabled && is_touch && is_pressed;
        if !follows {
            return;
        }
        hold.moves_after_touch.update_value(|moves| *moves += 1);
        let (x, y) = hold.down_at.get_value();
        let dx = x - f64::from(event.client_x());
        let dy = y - f64::from(event.client_y());
        let distance_squared = dx * dx + dy * dy;
        let scroll_squared = SCROLL_DISTANCE * SCROLL_DISTANCE;
        let is_scroll = distance_squared > scroll_squared;
        if is_scroll {
            hold.stop();
        }
    };
    let mouse_enter = move |event: ev::MouseEvent| {
        let disabled = is_disabled.get_untracked();
        let is_handled = event.default_prevented();
        let is_pressed = hold.is_pressed.get_value();
        let is_touching = hold.is_touching_button.get_value();
        let is_touch = hold.is_touch_like();
        let ignores = [disabled, is_handled, !is_pressed, is_touching, is_touch];
        let is_ignored = ignores.contains(&true);
        if is_ignored {
            return;
        }
        alt.set_value(event.alt_key());
        shift.set_value(event.shift_key());
        hold.start(tick);
    };
    let mouse_leave = move |_: ev::MouseEvent| {
        let is_touching = hold.is_touching_button.get_value();
        if is_touching {
            return;
        }
        hold.stop();
    };
    let click = move |event: ev::MouseEvent| {
        let disabled = is_disabled.get_untracked();
        if disabled {
            event.prevent_default();
            return;
        }
        let skips = skips_click(hold, &event);
        if skips {
            return;
        }
        context.commit_typed(reason);
        let amount = context
            .rules
            .step_amount(event.alt_key(), event.shift_key());
        context.increment(amount, direction, None, reason);
    };
    let aria_disabled = move || is_disabled.get().to_string();
    let content = children();

    view! {
        <button
            type="button"
            tabindex="-1"
            aria-disabled=aria_disabled
            aria-label=label
            aria-controls=move || context.id.get()
            style=STEPPER_STYLE
            data-disabled=move || state.get().data_disabled()
            data-touched=move || state.get().data_touched()
            data-dirty=move || state.get().data_dirty()
            data-valid=move || state.get().data_valid()
            data-invalid=move || state.get().data_invalid()
            data-filled=move || state.get().data_filled()
            data-focused=move || state.get().data_focused()
            class=move || class.get()
            on:touchstart=move |_| hold.is_touching_button.set_value(true)
            on:touchend=move |_| hold.is_touching_button.set_value(false)
            on:pointerdown=pointer_down
            on:pointerup=pointer_up
            on:pointermove=pointer_move
            on:mouseenter=mouse_enter
            on:mouseleave=mouse_leave
            on:mouseup=mouse_leave
            on:click=click
        >
            {content}
        </button>
    }
}

/// Whether a click is the end of a press the hold already stepped for: a
/// mouse click with a count, or a touch that held. A click from the
/// keyboard or a screen reader has no count and steps.
fn skips_click(hold: Hold, event: &ev::MouseEvent) -> bool {
    let is_handled = event.default_prevented();
    if is_handled {
        return true;
    }
    let is_touch = hold.is_touch_like();
    if is_touch {
        return hold.ignores_click.get_value();
    }
    event.detail() != 0
}

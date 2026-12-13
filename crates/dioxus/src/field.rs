//! The headless field: Base UI's `Field`, for Dioxus. It ties a label, a
//! control, descriptions and errors together with ids, shows the field's
//! state on each of them as data attributes, and validates the control.
//!
//! ```ignore
//! use ndekoui_dioxus::field::{Field, FieldDescription, FieldError, FieldLabel};
//! use ndekoui_dioxus::input::Input;
//!
//! rsx! {
//!     Field {
//!         FieldLabel { "Email" }
//!         Input { r#type: "email", required: true }
//!         FieldDescription { "We send the sign-in code to this address." }
//!         FieldError {}
//!     }
//! }
//! ```
//!
//! The control validates on Enter, on blur with `ValidationMode::OnBlur`,
//! and on each change with `ValidationMode::OnChange`: the browser's
//! constraint checks first, then the field's own `validate`. An invalid
//! field shows `data-invalid` on its parts and `aria-invalid` on its
//! control, and its `FieldError` shows the messages. Scripts read the
//! control's checks, since Dioxus desktop and mobile run Rust outside the
//! webview.

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_core::field::{
    ControlChecks, FieldState, Recheck, Validation, Validity, ValidityData, cleared, error_shows,
    recheck, validate,
};
use serde::Deserialize;

use crate::id::use_id;
use crate::labelable::Labelable;
use crate::motion::{render_deferred_steps, use_transition_status};
use crate::time::wait_ms;

pub use ndekoui_core::field::{ErrorMatch, ValidationMode, ValidityCheck};
/// The element a description is drawn as, from `ndekoui_core::popup`.
pub use ndekoui_core::popup::DescriptionElement;

/// Answers the checks the browser made of the control whose id arrives, or
/// `null` when it is not in the page.
const READ_CHECKS: &str = r#"
const controlId = await dioxus.recv();
const control = document.getElementById(controlId);
if (!control || !control.validity) {
  return null;
}
const state = control.validity;
return {
  validity: {
    badInput: state.badInput,
    customError: state.customError,
    patternMismatch: state.patternMismatch,
    rangeOverflow: state.rangeOverflow,
    rangeUnderflow: state.rangeUnderflow,
    stepMismatch: state.stepMismatch,
    tooLong: state.tooLong,
    tooShort: state.tooShort,
    typeMismatch: state.typeMismatch,
    valueMissing: state.valueMissing,
    valid: state.valid,
  },
  message: control.validationMessage,
  willValidate: control.willValidate,
};
"#;

/// Gives the control whose id arrives the message that follows as its
/// custom validity, and answers the custom message it displaced.
const OWN_VALIDITY: &str = r#"
const [controlId, message] = await dioxus.recv();
const control = document.getElementById(controlId);
if (!control) {
  return "";
}
const displaced = control.validity.customError ? control.validationMessage : "";
control.setCustomValidity(message);
return displaced;
"#;

/// Gives back the custom validity a field displaced on the control whose
/// id arrives, unless another message took the field's place.
const GIVE_BACK_VALIDITY: &str = r#"
const [controlId, owned, displaced] = await dioxus.recv();
const control = document.getElementById(controlId);
if (!control) {
  return true;
}
if (!control.willValidate || control.validationMessage === owned) {
  control.setCustomValidity(displaced);
}
return true;
"#;

/// Keeps a second press on the label whose id arrives from selecting text,
/// unless it lands on a control inside it, as Base UI's native label does.
const KEEP_TEXT_UNSELECTED: &str = r#"
const labelId = await dioxus.recv();
const label = document.getElementById(labelId);
if (!label || label.__ndekouiKeepsTextUnselected) {
  return;
}
label.__ndekouiKeepsTextUnselected = true;
label.addEventListener("mousedown", (event) => {
  const target = event.target instanceof Element ? event.target : null;
  if (target && target.closest("button,input,select,textarea")) {
    return;
  }
  if (!event.defaultPrevented && event.detail > 1) {
    event.preventDefault();
  }
});
"#;

/// The checks a script read from the page.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageChecks {
    validity: PageValidity,
    message: String,
    will_validate: bool,
}

/// The browser's `ValidityState`, as a script read it.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PageValidity {
    bad_input: bool,
    custom_error: bool,
    pattern_mismatch: bool,
    range_overflow: bool,
    range_underflow: bool,
    step_mismatch: bool,
    too_long: bool,
    too_short: bool,
    type_mismatch: bool,
    value_missing: bool,
    valid: bool,
}

impl PageChecks {
    fn into_checks(self) -> ControlChecks {
        let state = self.validity;
        let validity = Validity {
            bad_input: state.bad_input,
            custom_error: state.custom_error,
            pattern_mismatch: state.pattern_mismatch,
            range_overflow: state.range_overflow,
            range_underflow: state.range_underflow,
            step_mismatch: state.step_mismatch,
            too_long: state.too_long,
            too_short: state.too_short,
            type_mismatch: state.type_mismatch,
            value_missing: state.value_missing,
            valid: Some(state.valid),
        };
        ControlChecks {
            validity,
            message: self.message,
            will_validate: self.will_validate,
        }
    }
}

/// The custom validity the field gave its control, with the message it
/// displaced, which it gives back once its own message goes.
#[derive(Clone)]
struct OwnedValidity {
    control_id: String,
    message: String,
    displaced: String,
}

/// How the field validates, as its caller last rendered it.
#[derive(Clone, Copy)]
struct Settings {
    mode: ValidationMode,
    debounce_ms: u32,
    validate: Option<Callback<String, Vec<String>>>,
}

/// What a field tells its parts and its control.
#[derive(Clone, Copy)]
pub(crate) struct FieldContext {
    invalid: Memo<bool>,
    disabled: Memo<bool>,
    settings: CopyValue<Settings>,
    touched: Signal<bool>,
    dirty: Signal<bool>,
    filled: Signal<bool>,
    focused: Signal<bool>,
    /// Whether the user has made the value differ from its start once:
    /// a missing value counts from then on.
    marked_dirty: CopyValue<bool>,
    validity_data: Signal<ValidityData>,
    has_initial_value: CopyValue<bool>,
    /// The id of the field's control.
    control: CopyValue<Option<String>>,
    owned_validity: CopyValue<Option<OwnedValidity>>,
    timer: CopyValue<Option<Task>>,
    /// Counts the validations, so only the latest one publishes.
    runs: CopyValue<u64>,
}

impl FieldContext {
    /// The field around the caller, if any: a hook.
    pub(crate) fn use_around() -> Option<Self> {
        use_hook(try_consume_context::<Self>)
    }

    /// The state the field shows on its parts.
    pub(crate) fn state(self) -> FieldState {
        let disabled = *self.disabled.read();
        let invalid = *self.invalid.read();
        let validated = self.validity_data.read().validity.valid;
        let valid = FieldState::validity_of(invalid, disabled, validated);
        FieldState {
            disabled,
            touched: *self.touched.read(),
            dirty: *self.dirty.read(),
            valid,
            filled: *self.filled.read(),
            focused: *self.focused.read(),
        }
    }

    /// Whether the field ignores the user.
    pub(crate) fn is_disabled(self) -> bool {
        *self.disabled.read()
    }

    /// Whether `value` differs from the value the control started with.
    pub(crate) fn is_dirty_value(self, value: &str) -> bool {
        let Ok(data) = self.validity_data.try_peek() else {
            return false;
        };
        data.is_dirty(value)
    }

    /// Whether leaving the control validates the field.
    pub(crate) fn validates_on_blur(self) -> bool {
        let settings = *self.settings.peek();
        settings.mode.validates_on_blur()
    }

    pub(crate) fn set_touched(self, touched: bool) {
        write_if_changed(self.touched, touched);
    }

    pub(crate) fn set_dirty(self, dirty: bool) {
        if dirty {
            let mut marked_dirty = self.marked_dirty;
            marked_dirty.set(true);
        }
        write_if_changed(self.dirty, dirty);
    }

    pub(crate) fn set_filled(self, filled: bool) {
        write_if_changed(self.filled, filled);
    }

    /// Sets whether the control has focus. A change is a discrete update,
    /// as Base UI's `setFocused` in a focus event: entry steps waiting for
    /// their task move on with it, as React renders them together.
    pub(crate) fn set_focused(self, focused: bool) {
        let Ok(current) = self.focused.try_peek() else {
            return;
        };
        let has_changed = *current != focused;
        drop(current);
        if !has_changed {
            return;
        }
        write_if_changed(self.focused, focused);
        render_deferred_steps();
    }

    /// Makes the element `control_id` the field's control, and keeps the
    /// value it starts with, once, to tell when the field turns dirty.
    pub(crate) fn register_control(self, control_id: String, starting_value: String) {
        let mut control = self.control;
        control.set(Some(control_id));
        let mut has_initial_value = self.has_initial_value;
        let has_value = *has_initial_value.peek();
        if has_value {
            return;
        }
        has_initial_value.set(true);
        let mut validity_data = self.validity_data;
        if let Ok(mut data) = validity_data.try_write() {
            data.initial_value = Some(starting_value);
        }
    }

    /// Forgets the control that leaves the page, and any validation it
    /// waited for.
    pub(crate) fn forget_control(self) {
        let mut control = self.control;
        if let Ok(mut current) = control.try_write() {
            *current = None;
        }
        self.stop_waiting();
    }

    /// Validates the control's `value` in full: Base UI's `commit`.
    pub(crate) fn commit(self, value: String) {
        self.stop_waiting();
        spawn(self.commit_now(value));
    }

    /// Follows a change of the control's `value`: validates it with
    /// `ValidationMode::OnChange`, after the debounce time when one is set,
    /// else checks the field again if it is invalid.
    pub(crate) fn change(self, value: String) {
        self.stop_waiting();
        let settings = *self.settings.peek();
        let validates_on_change = settings.mode.validates_on_change();
        if !validates_on_change {
            spawn(self.recheck(value));
            return;
        }
        let has_value = !value.is_empty();
        let waits = has_value && settings.debounce_ms > 0;
        if !waits {
            spawn(self.commit_now(value));
            return;
        }
        let delay = u64::from(settings.debounce_ms);
        let task = spawn(async move {
            wait_ms(delay).await;
            self.commit_now(value).await;
        });
        let mut timer = self.timer;
        timer.set(Some(task));
    }

    async fn commit_now(self, value: String) {
        let run = self.next_run();
        self.give_back_validity().await;
        let control_id = self.control_id();
        let checks = match &control_id {
            Some(id) => read_checks(id).await,
            None => None,
        };
        let is_latest = self.is_run(run);
        if !is_latest {
            return;
        }
        let is_marked_dirty = *self.marked_dirty.peek();
        let settings = *self.settings.peek();
        let validates_on_change = settings.mode.validates_on_change();
        let validation = validate(
            checks.as_ref(),
            is_marked_dirty,
            validates_on_change,
            || run_validate(settings.validate, &value),
        );
        let message = validation.custom_validity.clone();
        self.publish(validation, value);
        let (Some(id), Some(message)) = (control_id, message) else {
            return;
        };
        self.own_validity(id, message).await;
    }

    /// Base UI's `commit(value, true)`: a field that is invalid turns valid
    /// once the value is back, or validates again while it is missing.
    async fn recheck(self, value: String) {
        let run = self.next_run();
        let Some(control_id) = self.control_id() else {
            return;
        };
        let checks = read_checks(&control_id).await;
        let Some(checks) = checks else {
            return;
        };
        let is_latest = self.is_run(run);
        if !is_latest {
            return;
        }
        let field_valid = self.state_peeked().valid;
        let next = recheck(field_valid, checks.validity);
        match next {
            Recheck::Keep => {}
            Recheck::Clear => self.clear(control_id, value).await,
            Recheck::Validate => self.commit_now(value).await,
        }
    }

    /// Turns the field valid, keeping only an error set outside it.
    async fn clear(self, control_id: String, value: String) {
        let run = self.next_run();
        self.give_back_validity().await;
        let checks = read_checks(&control_id).await;
        let is_latest = self.is_run(run);
        if !is_latest {
            return;
        }
        let validation = cleared(checks.as_ref());
        self.publish(validation, value);
    }

    fn state_peeked(self) -> FieldState {
        let disabled = *self.disabled.peek();
        let invalid = *self.invalid.peek();
        let validated = self.validity_data.peek().validity.valid;
        let valid = FieldState::validity_of(invalid, disabled, validated);
        FieldState {
            disabled,
            valid,
            ..FieldState::default()
        }
    }

    fn control_id(self) -> Option<String> {
        let Ok(control) = self.control.try_peek() else {
            return None;
        };
        control.clone()
    }

    fn next_run(self) -> u64 {
        let mut runs = self.runs;
        let current = *runs.peek();
        let next = current + 1;
        runs.set(next);
        next
    }

    fn is_run(self, run: u64) -> bool {
        let Ok(current) = self.runs.try_peek() else {
            return false;
        };
        *current == run
    }

    fn publish(self, validation: Validation, value: String) {
        let mut validity_data = self.validity_data;
        let Ok(mut data) = validity_data.try_write() else {
            return;
        };
        let published = data.published(validation, Some(value));
        *data = published;
    }

    /// Gives the control the field's own `message` as its custom validity,
    /// keeping the one it displaces.
    async fn own_validity(self, control_id: String, message: String) {
        let owned = normalized_lines(&message);
        let script = document::eval(OWN_VALIDITY);
        let sent = script.send((control_id.clone(), owned.clone()));
        if sent.is_err() {
            return;
        }
        let answer = script.join::<String>().await;
        let displaced = answer.unwrap_or_default();
        let record = OwnedValidity {
            control_id,
            message: owned,
            displaced,
        };
        let mut owned_validity = self.owned_validity;
        if let Ok(mut current) = owned_validity.try_write() {
            *current = Some(record);
        }
    }

    /// Takes the field's own custom validity back off its control, and
    /// gives back the one it displaced, unless another took its place.
    async fn give_back_validity(self) {
        let mut owned_validity = self.owned_validity;
        let Ok(mut current) = owned_validity.try_write() else {
            return;
        };
        let taken = current.take();
        drop(current);
        let Some(record) = taken else {
            return;
        };
        let script = document::eval(GIVE_BACK_VALIDITY);
        let sent = script.send((record.control_id, record.message, record.displaced));
        if sent.is_err() {
            return;
        }
        let _ = script.join::<bool>().await;
    }

    fn stop_waiting(self) {
        let mut timer = self.timer;
        let Ok(mut current) = timer.try_write() else {
            return;
        };
        let started = current.take();
        drop(current);
        if let Some(task) = started {
            task.cancel();
        }
    }
}

/// Base UI's `Field.Root`: a `<div>` that ties its label, control,
/// descriptions and errors together, and shows the field's state on each
/// of them: `data-disabled`, `data-touched`, `data-dirty`, `data-valid` or
/// `data-invalid`, `data-filled` and `data-focused`. Other attributes reach
/// the `<div>` through `attributes`.
#[component]
pub fn Field(
    /// Whether the field and its control ignore the user.
    #[props(default)]
    disabled: bool,
    /// Whether the field is invalid, whatever its validation found, for a
    /// part that checks the value itself.
    #[props(default)]
    invalid: bool,
    /// When the field validates its control, besides Enter.
    #[props(default)]
    validation_mode: ValidationMode,
    /// How long a change waits before it validates, in milliseconds, with
    /// `ValidationMode::OnChange`.
    #[props(default)]
    validation_debounce_time: u32,
    /// The field's own check of the value, once the browser's pass: the
    /// messages of what is wrong, none when it is fine.
    validate: Option<Callback<String, Vec<String>>>,
    /// The classes of the `<div>`.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    /// The label, the control and the messages.
    children: Element,
) -> Element {
    Labelable::use_provide();
    let invalid_now = use_memo(use_reactive((&invalid,), |(invalid,)| invalid));
    let disabled_now = use_memo(use_reactive((&disabled,), |(disabled,)| disabled));
    let current_settings = Settings {
        mode: validation_mode,
        debounce_ms: validation_debounce_time,
        validate,
    };
    let mut settings = use_hook(|| CopyValue::new(current_settings));
    settings.set(current_settings);
    let field = use_context_provider(|| FieldContext {
        invalid: invalid_now,
        disabled: disabled_now,
        settings,
        touched: Signal::new(false),
        dirty: Signal::new(false),
        filled: Signal::new(false),
        focused: Signal::new(false),
        marked_dirty: CopyValue::new(false),
        validity_data: Signal::new(ValidityData::default()),
        has_initial_value: CopyValue::new(false),
        control: CopyValue::new(None),
        owned_validity: CopyValue::new(None),
        timer: CopyValue::new(None),
        runs: CopyValue::new(0),
    });
    use_drop(move || field.stop_waiting());
    let state = field.state();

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
            ..attributes,
            {children}
        }
    }
}

/// Base UI's `Field.Label`: a `<label>` that points at the field's control
/// and names it, with the field's state attributes. Pressed twice in a row,
/// it selects no text. Other attributes reach the `<label>` through
/// `attributes`.
#[component]
pub fn FieldLabel(
    /// `id`, in place of the one the part makes.
    #[props(into)]
    id: Option<String>,
    /// The classes of the `<label>`.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes, extends = label)] attributes: Vec<Attribute>,
    /// The label's text.
    children: Element,
) -> Element {
    let field = FieldContext::use_around();
    let labelable = Labelable::use_around();
    let made_id = use_id();
    let label_id = id.unwrap_or(made_id);
    let mut listed = use_hook(|| CopyValue::new(None::<String>));
    // Effects run once the page has the render, and never on the server.
    let register = use_reactive((&label_id,), move |(label_id,)| {
        let script = document::eval(KEEP_TEXT_UNSELECTED);
        let _ = script.send(label_id.clone());
        let Some(labelable) = labelable else {
            return;
        };
        let before = listed.peek().clone();
        if let Some(previous) = before {
            labelable.forget_label(&previous);
        }
        labelable.set_label(label_id.clone());
        listed.set(Some(label_id));
    });
    use_effect(register);
    use_drop(move || {
        let Some(labelable) = labelable else {
            return;
        };
        let Ok(current) = listed.try_peek() else {
            return;
        };
        let before = current.clone();
        drop(current);
        if let Some(previous) = before {
            labelable.forget_label(&previous);
        }
    });
    let control_id = labelable.map(Labelable::control_id);
    let state = state_of(field);

    rsx! {
        label {
            id: label_id,
            r#for: control_id,
            class,
            "data-disabled": state.data_disabled(),
            "data-touched": state.data_touched(),
            "data-dirty": state.data_dirty(),
            "data-valid": state.data_valid(),
            "data-invalid": state.data_invalid(),
            "data-filled": state.data_filled(),
            "data-focused": state.data_focused(),
            ..attributes,
            {children}
        }
    }
}

/// Base UI's `Field.Description`: a `<p>`, or the element `element` names,
/// as `render={<div />}` draws it, that describes the field's control
/// through its `aria-describedby`, with the field's state attributes.
/// Other attributes reach the element through `attributes`.
#[component]
pub fn FieldDescription(
    /// `id`, in place of the one the part makes.
    #[props(into)]
    id: Option<String>,
    /// The classes of the element.
    #[props(into)]
    class: Option<String>,
    /// The element the description is drawn as.
    #[props(default)]
    element: DescriptionElement,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    /// The description.
    children: Element,
) -> Element {
    let field = FieldContext::use_around();
    let labelable = Labelable::use_around();
    let made_id = use_id();
    let description_id = id.unwrap_or(made_id);
    let mut listed = use_hook(|| CopyValue::new(None::<String>));
    // Effects run once the page has the render, and never on the server.
    let register = use_reactive((&description_id,), move |(description_id,)| {
        let Some(labelable) = labelable else {
            return;
        };
        let before = listed.peek().clone();
        if let Some(previous) = before {
            labelable.remove_message(&previous);
        }
        labelable.add_message(description_id.clone());
        listed.set(Some(description_id));
    });
    use_effect(register);
    use_drop(move || forget_message(labelable, listed));
    let state = state_of(field);
    let is_div = element == DescriptionElement::Div;
    if is_div {
        return rsx! {
            div {
                id: description_id,
                class,
                "data-disabled": state.data_disabled(),
                "data-touched": state.data_touched(),
                "data-dirty": state.data_dirty(),
                "data-valid": state.data_valid(),
                "data-invalid": state.data_invalid(),
                "data-filled": state.data_filled(),
                "data-focused": state.data_focused(),
                ..attributes,
                {children}
            }
        };
    }

    rsx! {
        p {
            id: description_id,
            class,
            "data-disabled": state.data_disabled(),
            "data-touched": state.data_touched(),
            "data-dirty": state.data_dirty(),
            "data-valid": state.data_valid(),
            "data-invalid": state.data_invalid(),
            "data-filled": state.data_filled(),
            "data-focused": state.data_focused(),
            ..attributes,
            {children}
        }
    }
}

/// Base UI's `Field.Error`: a `<div>` drawn while the field's validation
/// failed, or as `matching` says, that describes the control while it
/// shows. It enters with `data-starting-style` and leaves with
/// `data-ending-style`, so its CSS transitions play. Without children, it
/// shows the validation's message, or a list of them. Other attributes
/// reach the `<div>` through `attributes`.
#[component]
pub fn FieldError(
    /// What shows the error: Base UI's `match`.
    #[props(default)]
    matching: ErrorMatch,
    /// `id`, in place of the one the part makes.
    #[props(into)]
    id: Option<String>,
    /// The classes of the `<div>`.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    /// The error's text, in place of the validation's messages.
    children: Option<Element>,
) -> Element {
    let field = FieldContext::use_around();
    let labelable = Labelable::use_around();
    let made_id = use_id();
    let error_id = id.unwrap_or(made_id);
    let state = state_of(field);
    let data = validity_data_of(field);
    let is_shown = error_shows(matching, state.disabled, data.validity);
    let mut listed = use_hook(|| CopyValue::new(None::<String>));
    // Effects run once the page has the render, and never on the server.
    let register = use_reactive((&is_shown, &error_id), move |(is_shown, error_id)| {
        let Some(labelable) = labelable else {
            return;
        };
        let before = listed.peek().clone();
        if let Some(previous) = before {
            labelable.remove_message(&previous);
            listed.set(None);
        }
        if !is_shown {
            return;
        }
        labelable.add_message(error_id.clone());
        listed.set(Some(error_id));
    });
    use_effect(register);
    use_drop(move || forget_message(labelable, listed));
    // The message stays while the error leaves, as Base UI keeps the last
    // one it drew.
    let mut last_errors = use_hook(|| CopyValue::new(Vec::<String>::new()));
    if is_shown {
        last_errors.set(data.errors.clone());
    }
    let errors = last_errors.peek().clone();
    let transition = use_transition_status(is_shown);
    if !transition.is_mounted() {
        return rsx! {};
    }
    let content = match children {
        Some(given) => given,
        None => messages_view(errors),
    };

    rsx! {
        div {
            id: error_id,
            class,
            "data-disabled": state.data_disabled(),
            "data-touched": state.data_touched(),
            "data-dirty": state.data_dirty(),
            "data-valid": state.data_valid(),
            "data-invalid": state.data_invalid(),
            "data-filled": state.data_filled(),
            "data-focused": state.data_focused(),
            "data-starting-style": transition.starting_style(),
            "data-ending-style": transition.ending_style(),
            "data-ndekoui-transition": transition.mark(),
            onmounted: move |_| transition.on_mounted(),
            ..attributes,
            {content}
        }
    }
}

/// The state a part outside a field shows: none.
fn state_of(field: Option<FieldContext>) -> FieldState {
    let state = field.map(FieldContext::state);
    state.unwrap_or_default()
}

/// The state a control shows: its field's, disabled while either the field
/// or the control is.
pub(crate) fn control_state_of(field: Option<FieldContext>, is_disabled: bool) -> FieldState {
    let state = state_of(field);
    FieldState {
        disabled: is_disabled,
        ..state
    }
}

fn validity_data_of(field: Option<FieldContext>) -> ValidityData {
    let Some(field) = field else {
        return ValidityData::default();
    };
    let data = field.validity_data.read();
    data.clone()
}

/// Takes the message a part listed out of its field's descriptions.
fn forget_message(labelable: Option<Labelable>, listed: CopyValue<Option<String>>) {
    let Some(labelable) = labelable else {
        return;
    };
    let Ok(current) = listed.try_peek() else {
        return;
    };
    let before = current.clone();
    drop(current);
    if let Some(previous) = before {
        labelable.remove_message(&previous);
    }
}

/// The validation's messages: one as text, several as a list.
fn messages_view(errors: Vec<String>) -> Element {
    let has_several = errors.len() > 1;
    if has_several {
        return rsx! {
            ul {
                for message in errors {
                    li { key: "{message}", "{message}" }
                }
            }
        };
    }
    let first = errors.into_iter().next();
    let message = first.unwrap_or_default();
    rsx! { "{message}" }
}

/// The checks the browser made of the control `control_id`, if it is in
/// the page. A renderer without scripts gives none.
async fn read_checks(control_id: &str) -> Option<ControlChecks> {
    let script = document::eval(READ_CHECKS);
    let sent = script.send(control_id.to_string());
    sent.ok()?;
    let answer = script.join::<Option<PageChecks>>().await;
    let found = answer.ok().flatten()?;
    Some(found.into_checks())
}

fn run_validate(validate: Option<Callback<String, Vec<String>>>, value: &str) -> Vec<String> {
    let Some(validate) = validate else {
        return Vec::new();
    };
    let given = value.to_string();
    validate.call(given)
}

/// Writes `value` into `signal` unless it already holds it, so readers
/// redraw only on a change.
fn write_if_changed(signal: Signal<bool>, value: bool) {
    let mut signal = signal;
    let Ok(current) = signal.try_peek() else {
        return;
    };
    let is_same = *current == value;
    drop(current);
    if is_same {
        return;
    }
    if let Ok(mut held) = signal.try_write() {
        *held = value;
    }
}

/// `message` with each line break as `\n`.
fn normalized_lines(message: &str) -> String {
    let joined = message.replace("\r\n", "\n");
    joined.replace('\r', "\n")
}

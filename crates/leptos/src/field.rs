//! The headless field: Base UI's `Field`, for Leptos. It ties a label, a
//! control, descriptions and errors together with ids, shows the field's
//! state on each of them as data attributes, and validates the control.
//!
//! ```ignore
//! use ndekoui_leptos::field::{Field, FieldDescription, FieldError, FieldLabel};
//! use ndekoui_leptos::input::Input;
//!
//! view! {
//!     <Field>
//!         <FieldLabel>"Email"</FieldLabel>
//!         <Input attr:r#type="email" attr:required=true />
//!         <FieldDescription>"We send the sign-in code to this address."</FieldDescription>
//!         <FieldError />
//!     </Field>
//! }
//! ```
//!
//! The control validates on Enter, on blur with `ValidationMode::OnBlur`,
//! and on each change with `ValidationMode::OnChange`: the browser's
//! constraint checks first, then the field's own `validate`. An invalid
//! field shows `data-invalid` on its parts and `aria-invalid` on its
//! control, and its `FieldError` shows the messages.

use std::time::Duration;

use leptos::context::Provider;
use leptos::either::Either;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::field::{
    ControlChecks, FieldState, Recheck, Validation, Validity, ValidityData, cleared, error_shows,
    recheck, validate,
};
use web_sys::{Element, HtmlInputElement};

use crate::id::use_id;
use crate::labelable::Labelable;
use crate::motion::{render_deferred_steps, use_transition_status};

pub use ndekoui_core::field::{ErrorMatch, ValidationMode, ValidityCheck};
/// The element a description is drawn as, from `ndekoui_core::popup`.
pub use ndekoui_core::popup::DescriptionElement;

/// The elements a click on a label leaves alone.
const INTERACTIVE: &str = "button,input,select,textarea";

/// The custom validity the field gave its control, with the message it
/// displaced, which it gives back once its own message goes.
struct OwnedValidity {
    control: HtmlInputElement,
    message: String,
    displaced: String,
}

/// What a field tells its parts and its control.
#[derive(Clone, Copy)]
pub(crate) struct FieldContext {
    invalid: Signal<bool>,
    disabled: Signal<bool>,
    validation_mode: Signal<ValidationMode>,
    debounce_ms: Signal<u32>,
    validate: Option<Callback<String, Vec<String>>>,
    touched: RwSignal<bool>,
    dirty: RwSignal<bool>,
    filled: RwSignal<bool>,
    focused: RwSignal<bool>,
    /// Whether the user has made the value differ from its start once:
    /// a missing value counts from then on.
    marked_dirty: StoredValue<bool>,
    validity_data: RwSignal<ValidityData>,
    has_initial_value: StoredValue<bool>,
    control: StoredValue<Option<HtmlInputElement>, LocalStorage>,
    owned_validity: StoredValue<Option<OwnedValidity>, LocalStorage>,
    timer: StoredValue<Option<TimeoutHandle>>,
}

impl FieldContext {
    /// The field around the caller, if any.
    pub(crate) fn around() -> Option<Self> {
        use_context::<Self>()
    }

    /// The state the field shows on its parts.
    pub(crate) fn state(self) -> FieldState {
        let disabled = self.disabled.get();
        let invalid = self.invalid.get();
        let validated = self.validity_data.with(|data| data.validity.valid);
        let valid = FieldState::validity_of(invalid, disabled, validated);
        FieldState {
            disabled,
            touched: self.touched.get(),
            dirty: self.dirty.get(),
            valid,
            filled: self.filled.get(),
            focused: self.focused.get(),
        }
    }

    /// Whether the field ignores the user.
    pub(crate) fn is_disabled(self) -> bool {
        self.disabled.get()
    }

    /// Whether `value` differs from the value the control started with.
    pub(crate) fn is_dirty_value(self, value: &str) -> bool {
        let checked = self
            .validity_data
            .try_with_untracked(|data| data.is_dirty(value));
        checked.unwrap_or(false)
    }

    /// Whether leaving the control validates the field.
    ///
    /// False once the field is gone: Leptos disposes a view's reactive
    /// values before it takes the view's nodes out of the page, and
    /// Chromium blurs a focused control as it leaves the page, so this blur
    /// can come after the field's owner is gone (a dialog closing with the
    /// focus in its form).
    pub(crate) fn validates_on_blur(self) -> bool {
        let mode = self.validation_mode.try_get_untracked();
        let Some(mode) = mode else {
            return false;
        };
        mode.validates_on_blur()
    }

    pub(crate) fn set_touched(self, touched: bool) {
        let _ = self.touched.try_set(touched);
    }

    pub(crate) fn set_dirty(self, dirty: bool) {
        if dirty {
            let _ = self.marked_dirty.try_set_value(true);
        }
        let _ = self.dirty.try_set(dirty);
    }

    pub(crate) fn set_filled(self, filled: bool) {
        let _ = self.filled.try_set(filled);
    }

    /// Sets whether the control has focus. A change is a discrete update,
    /// as Base UI's `setFocused` in a focus event: entry steps waiting for
    /// their task move on with it, as React renders them together.
    pub(crate) fn set_focused(self, focused: bool) {
        let Some(current) = self.focused.try_get_untracked() else {
            return;
        };
        let has_changed = current != focused;
        if !has_changed {
            return;
        }
        self.focused.set(focused);
        render_deferred_steps();
    }

    /// Makes `control` the field's control, and keeps the value it starts
    /// with, once, to tell when the field turns dirty.
    pub(crate) fn register_control(self, control: HtmlInputElement) {
        let starting_value = control.value();
        let _ = self.control.try_set_value(Some(control));
        let has_initial_value = self.has_initial_value.try_get_value();
        let needs_initial_value = has_initial_value == Some(false);
        if !needs_initial_value {
            return;
        }
        let _ = self.has_initial_value.try_set_value(true);
        let _ = self
            .validity_data
            .try_update(|data| data.initial_value = Some(starting_value));
    }

    /// Forgets the control that leaves the page, and any validation it
    /// waited for.
    pub(crate) fn forget_control(self) {
        let _ = self.control.try_set_value(None);
        self.stop_waiting();
    }

    /// Validates the control's `value` in full: Base UI's `commit`.
    pub(crate) fn commit(self, value: String) {
        self.stop_waiting();
        self.give_back_validity();
        let control = self.current_control();
        let checks = control.as_ref().map(checks_of);
        let marked_dirty = self.marked_dirty.try_get_value();
        let is_marked_dirty = marked_dirty.unwrap_or(false);
        let mode = self.validation_mode.get_untracked();
        let validates_on_change = mode.validates_on_change();
        let validation = validate(
            checks.as_ref(),
            is_marked_dirty,
            validates_on_change,
            || self.run_validate(&value),
        );
        if let (Some(control), Some(message)) = (&control, &validation.custom_validity) {
            self.own_validity(control, message);
        }
        self.publish(validation, value);
    }

    /// Follows a change of the control's `value`: validates it with
    /// `ValidationMode::OnChange`, after the debounce time when one is set,
    /// else checks the field again if it is invalid.
    pub(crate) fn change(self, value: String) {
        self.stop_waiting();
        let mode = self.validation_mode.get_untracked();
        let validates_on_change = mode.validates_on_change();
        if !validates_on_change {
            self.recheck(value);
            return;
        }
        let debounce_ms = self.debounce_ms.get_untracked();
        let has_value = !value.is_empty();
        let waits = has_value && debounce_ms > 0;
        if !waits {
            self.commit(value);
            return;
        }
        let milliseconds = u64::from(debounce_ms);
        let delay = Duration::from_millis(milliseconds);
        let started = set_timeout_with_handle(move || self.commit(value), delay);
        let _ = self.timer.try_set_value(started.ok());
    }

    /// Base UI's `commit(value, true)`: a field that is invalid turns valid
    /// once the value is back, or validates again while it is missing.
    fn recheck(self, value: String) {
        let Some(control) = self.current_control() else {
            return;
        };
        let field_valid = self.state_untracked().valid;
        let checks = checks_of(&control);
        let next = recheck(field_valid, checks.validity);
        match next {
            Recheck::Keep => {}
            Recheck::Clear => self.clear(&control, value),
            Recheck::Validate => self.commit(value),
        }
    }

    /// Turns the field valid, keeping only an error set outside it.
    fn clear(self, control: &HtmlInputElement, value: String) {
        self.give_back_validity();
        let checks = checks_of(control);
        let validation = cleared(Some(&checks));
        self.publish(validation, value);
    }

    fn state_untracked(self) -> FieldState {
        untrack(move || self.state())
    }

    fn current_control(self) -> Option<HtmlInputElement> {
        let stored = self.control.try_get_value();
        stored.flatten()
    }

    fn run_validate(self, value: &str) -> Vec<String> {
        let Some(validate) = self.validate else {
            return Vec::new();
        };
        let given = value.to_string();
        validate.run(given)
    }

    fn publish(self, validation: Validation, value: String) {
        let _ = self.validity_data.try_update(|data| {
            let published = data.published(validation, Some(value));
            *data = published;
        });
    }

    /// Gives `control` the field's own `message` as its custom validity,
    /// keeping the one it displaces.
    fn own_validity(self, control: &HtmlInputElement, message: &str) {
        let displaced = custom_message_of(control);
        let owned = normalized_lines(message);
        control.set_custom_validity(&owned);
        let record = OwnedValidity {
            control: control.clone(),
            message: owned,
            displaced,
        };
        let _ = self.owned_validity.try_set_value(Some(record));
    }

    /// Takes the field's own custom validity back off its control, and
    /// gives back the one it displaced, unless another took its place.
    fn give_back_validity(self) {
        let taken = self.owned_validity.try_update_value(Option::take);
        let Some(Some(record)) = taken else {
            return;
        };
        let applies = record.control.will_validate();
        let current = record.control.validation_message();
        let message = current.unwrap_or_default();
        let is_still_owned = message == record.message;
        let gives_back = !applies || is_still_owned;
        if gives_back {
            record.control.set_custom_validity(&record.displaced);
        }
    }

    fn stop_waiting(self) {
        let taken = self.timer.try_update_value(Option::take);
        let Some(Some(handle)) = taken else {
            return;
        };
        handle.clear();
    }
}

/// Base UI's `Field.Root`: a `<div>` that ties its label, control,
/// descriptions and errors together, and shows the field's state on each
/// of them: `data-disabled`, `data-touched`, `data-dirty`, `data-valid` or
/// `data-invalid`, `data-filled` and `data-focused`. Other attributes reach
/// the `<div>` through `attr:`.
#[component]
pub fn Field(
    /// Whether the field and its control ignore the user.
    #[prop(into, optional)]
    disabled: Signal<bool>,
    /// Whether the field is invalid, whatever its validation found, for a
    /// part that checks the value itself.
    #[prop(into, optional)]
    invalid: Signal<bool>,
    /// When the field validates its control, besides Enter.
    #[prop(into, optional)]
    validation_mode: Signal<ValidationMode>,
    /// How long a change waits before it validates, in milliseconds, with
    /// `ValidationMode::OnChange`.
    #[prop(into, optional)]
    validation_debounce_time: Signal<u32>,
    /// The field's own check of the value, once the browser's pass: the
    /// messages of what is wrong, none when it is fine.
    #[prop(into, optional)]
    validate: Option<Callback<String, Vec<String>>>,
    /// The classes of the `<div>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The label, the control and the messages.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let labelable = Labelable::new();
    let field = FieldContext {
        invalid,
        disabled,
        validation_mode,
        debounce_ms: validation_debounce_time,
        validate,
        touched: RwSignal::new(false),
        dirty: RwSignal::new(false),
        filled: RwSignal::new(false),
        focused: RwSignal::new(false),
        marked_dirty: StoredValue::new(false),
        validity_data: RwSignal::new(ValidityData::default()),
        has_initial_value: StoredValue::new(false),
        control: StoredValue::new_local(None),
        owned_validity: StoredValue::new_local(None),
        timer: StoredValue::new(None),
    };
    on_cleanup(move || field.stop_waiting());
    let state = Signal::derive(move || field.state());

    view! {
        <div
            class=move || class.get()
            data-disabled=move || state.get().data_disabled()
            data-touched=move || state.get().data_touched()
            data-dirty=move || state.get().data_dirty()
            data-valid=move || state.get().data_valid()
            data-invalid=move || state.get().data_invalid()
            data-filled=move || state.get().data_filled()
            data-focused=move || state.get().data_focused()
        >
            <Provider value=labelable>
                <Provider value=field>{children.map(|children| children())}</Provider>
            </Provider>
        </div>
    }
}

/// Base UI's `Field.Label`: a `<label>` that points at the field's control
/// and names it, with the field's state attributes. Pressed twice in a row,
/// it selects no text. Other attributes reach the `<label>` through
/// `attr:`.
#[component]
pub fn FieldLabel(
    /// `id`, in place of the one the part makes.
    #[prop(into, optional)]
    id: Option<String>,
    /// The classes of the `<label>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The label's text.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let field = FieldContext::around();
    let labelable = Labelable::around();
    let label_id = id.unwrap_or_else(use_id);
    if let Some(labelable) = labelable {
        let registered = label_id.clone();
        let forgotten = label_id.clone();
        // Effects run after mount, and never on the server.
        Effect::new(move |_| labelable.set_label(registered.clone()));
        on_cleanup(move || labelable.forget_label(&forgotten));
    }
    let control_id = move || labelable.map(Labelable::control_id);
    let state = Signal::derive(move || state_of(field));
    let content = children.map(|children| children());

    view! {
        <label
            id=label_id
            r#for=control_id
            class=move || class.get()
            data-disabled=move || state.get().data_disabled()
            data-touched=move || state.get().data_touched()
            data-dirty=move || state.get().data_dirty()
            data-valid=move || state.get().data_valid()
            data-invalid=move || state.get().data_invalid()
            data-filled=move || state.get().data_filled()
            data-focused=move || state.get().data_focused()
            on:mousedown=keep_text_unselected
        >
            {content}
        </label>
    }
}

/// Base UI's `Field.Description`: a `<p>`, or the element `element` names,
/// as `render={<div />}` draws it, that describes the field's control
/// through its `aria-describedby`, with the field's state attributes.
/// Other attributes reach the element through `attr:`.
#[component]
pub fn FieldDescription(
    /// `id`, in place of the one the part makes.
    #[prop(into, optional)]
    id: Option<String>,
    /// The classes of the element.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The element the description is drawn as.
    #[prop(optional)]
    element: DescriptionElement,
    /// The description.
    #[prop(optional)]
    children: Option<Children>,
) -> impl IntoView {
    let field = FieldContext::around();
    let labelable = Labelable::around();
    let description_id = id.unwrap_or_else(use_id);
    if let Some(labelable) = labelable {
        let listed = description_id.clone();
        let removed = description_id.clone();
        // Effects run after mount, and never on the server.
        Effect::new(move |_| labelable.add_message(listed.clone()));
        on_cleanup(move || labelable.remove_message(&removed));
    }
    let state = Signal::derive(move || state_of(field));
    let content = children.map(|children| children());
    let is_div = element == DescriptionElement::Div;
    if is_div {
        return Either::Right(view! {
            <div
                id=description_id
                class=move || class.get()
                data-disabled=move || state.get().data_disabled()
                data-touched=move || state.get().data_touched()
                data-dirty=move || state.get().data_dirty()
                data-valid=move || state.get().data_valid()
                data-invalid=move || state.get().data_invalid()
                data-filled=move || state.get().data_filled()
                data-focused=move || state.get().data_focused()
            >
                {content}
            </div>
        });
    }

    Either::Left(view! {
        <p
            id=description_id
            class=move || class.get()
            data-disabled=move || state.get().data_disabled()
            data-touched=move || state.get().data_touched()
            data-dirty=move || state.get().data_dirty()
            data-valid=move || state.get().data_valid()
            data-invalid=move || state.get().data_invalid()
            data-filled=move || state.get().data_filled()
            data-focused=move || state.get().data_focused()
        >
            {content}
        </p>
    })
}

/// Base UI's `Field.Error`: a `<div>` drawn while the field's validation
/// failed, or as `matching` says, that describes the control while it
/// shows. It enters with `data-starting-style` and leaves with
/// `data-ending-style`, so its CSS transitions play. Without children, it
/// shows the validation's message, or a list of them. Other attributes
/// reach the `<div>` through `attr:`.
#[component]
pub fn FieldError(
    /// What shows the error: Base UI's `match`.
    #[prop(optional)]
    matching: ErrorMatch,
    /// `id`, in place of the one the part makes.
    #[prop(into, optional)]
    id: Option<String>,
    /// The classes of the `<div>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The error's text, in place of the validation's messages.
    #[prop(optional)]
    children: Option<ChildrenFn>,
) -> impl IntoView {
    let field = FieldContext::around();
    let labelable = Labelable::around();
    let error_id = id.unwrap_or_else(use_id);
    let validity_data = move || {
        let known = field.map(|field| field.validity_data.get());
        known.unwrap_or_default()
    };
    let is_shown = Signal::derive(move || {
        let state = state_of(field);
        let data = validity_data();
        error_shows(matching, state.disabled, data.validity)
    });
    if let Some(labelable) = labelable {
        let listed = error_id.clone();
        let removed = error_id.clone();
        // Effects run after mount, and never on the server.
        Effect::new(move |was_shown: Option<bool>| {
            let shows = is_shown.get();
            let had_shown = was_shown.unwrap_or(false);
            let appears = shows && !had_shown;
            let leaves = !shows && had_shown;
            if appears {
                labelable.add_message(listed.clone());
            }
            if leaves {
                labelable.remove_message(&listed);
            }
            shows
        });
        on_cleanup(move || labelable.remove_message(&removed));
    }
    let last_errors = RwSignal::new(Vec::<String>::new());
    // The message stays while the error leaves, as Base UI keeps the last
    // one it drew.
    Effect::new(move |_| {
        let shows = is_shown.get();
        if !shows {
            return;
        }
        let data = validity_data();
        last_errors.set(data.errors);
    });
    let shown_errors = move || {
        let shows = is_shown.get();
        if shows {
            return validity_data().errors;
        }
        last_errors.get()
    };
    let transition = use_transition_status(is_shown);
    let state = Signal::derive(move || state_of(field));
    let content = move || {
        let given = children.clone();
        if let Some(children) = given {
            return children().into_any();
        }
        let errors = shown_errors();
        messages_view(errors)
    };

    view! {
        <Show when=move || transition.is_mounted()>
            <div
                node_ref=transition.node()
                id=error_id.clone()
                class=move || class.get()
                data-disabled=move || state.get().data_disabled()
                data-touched=move || state.get().data_touched()
                data-dirty=move || state.get().data_dirty()
                data-valid=move || state.get().data_valid()
                data-invalid=move || state.get().data_invalid()
                data-filled=move || state.get().data_filled()
                data-focused=move || state.get().data_focused()
                data-starting-style=move || transition.starting_style()
                data-ending-style=move || transition.ending_style()
            >
                {content.clone()}
            </div>
        </Show>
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

/// The validation's messages: one as text, several as a list.
fn messages_view(errors: Vec<String>) -> AnyView {
    let has_several = errors.len() > 1;
    if has_several {
        let items = errors
            .into_iter()
            .map(|message| view! { <li>{message}</li> })
            .collect_view();
        return view! { <ul>{items}</ul> }.into_any();
    }
    let first = errors.into_iter().next();
    let message = first.unwrap_or_default();
    message.into_any()
}

/// Keeps a second press on the label from selecting text, unless it lands
/// on a control inside it, as Base UI's native label does.
fn keep_text_unselected(event: ev::MouseEvent) {
    let target = event.target();
    let element = target.and_then(|target| target.dyn_into::<Element>().ok());
    let inside_control = element.and_then(|element| element.closest(INTERACTIVE).ok().flatten());
    if inside_control.is_some() {
        return;
    }
    let is_repeated = event.detail() > 1;
    let selects_text = !event.default_prevented() && is_repeated;
    if selects_text {
        event.prevent_default();
    }
}

/// The checks the browser made of `control`.
fn checks_of(control: &HtmlInputElement) -> ControlChecks {
    let state = control.validity();
    let validity = Validity {
        bad_input: state.bad_input(),
        custom_error: state.custom_error(),
        pattern_mismatch: state.pattern_mismatch(),
        range_overflow: state.range_overflow(),
        range_underflow: state.range_underflow(),
        step_mismatch: state.step_mismatch(),
        too_long: state.too_long(),
        too_short: state.too_short(),
        type_mismatch: state.type_mismatch(),
        value_missing: state.value_missing(),
        valid: Some(state.valid()),
    };
    let message = control.validation_message();
    ControlChecks {
        validity,
        message: message.unwrap_or_default(),
        will_validate: control.will_validate(),
    }
}

/// The custom message `control` holds, if any.
fn custom_message_of(control: &HtmlInputElement) -> String {
    let state = control.validity();
    let has_custom = state.custom_error();
    if !has_custom {
        return String::new();
    }
    let message = control.validation_message();
    message.unwrap_or_default()
}

/// `message` with each line break as `\n`.
fn normalized_lines(message: &str) -> String {
    let joined = message.replace("\r\n", "\n");
    joined.replace('\r', "\n")
}

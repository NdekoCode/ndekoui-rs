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
pub use ndekoui_core::popup::DescriptionElement;

const INTERACTIVE: &str = "button,input,select,textarea";

struct OwnedValidity {
    control: HtmlInputElement,
    message: String,
    displaced: String,
}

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
    marked_dirty: StoredValue<bool>,
    validity_data: RwSignal<ValidityData>,
    has_initial_value: StoredValue<bool>,
    control: StoredValue<Option<HtmlInputElement>, LocalStorage>,
    owned_validity: StoredValue<Option<OwnedValidity>, LocalStorage>,
    timer: StoredValue<Option<TimeoutHandle>>,
}

impl FieldContext {
    pub(crate) fn around() -> Option<Self> {
        use_context::<Self>()
    }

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

    pub(crate) fn is_disabled(self) -> bool {
        self.disabled.get()
    }

    pub(crate) fn is_dirty_value(self, value: &str) -> bool {
        let checked = self
            .validity_data
            .try_with_untracked(|data| data.is_dirty(value));
        checked.unwrap_or(false)
    }

    // NOTE: Chromium blurs a control as it leaves the page, after Leptos disposed the field's values.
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

    pub(crate) fn forget_control(self) {
        let _ = self.control.try_set_value(None);
        self.stop_waiting();
    }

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

#[component]
pub fn Field(
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] invalid: Signal<bool>,
    #[prop(into, optional)] validation_mode: Signal<ValidationMode>,
    #[prop(into, optional)] validation_debounce_time: Signal<u32>,
    #[prop(into, optional)] validate: Option<Callback<String, Vec<String>>>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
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

#[component]
pub fn FieldLabel(
    #[prop(into, optional)] id: Option<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let field = FieldContext::around();
    let labelable = Labelable::around();
    let label_id = id.unwrap_or_else(use_id);
    if let Some(labelable) = labelable {
        let registered = label_id.clone();
        let forgotten = label_id.clone();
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

#[component]
pub fn FieldDescription(
    #[prop(into, optional)] id: Option<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] element: DescriptionElement,
    #[prop(optional)] children: Option<Children>,
) -> impl IntoView {
    let field = FieldContext::around();
    let labelable = Labelable::around();
    let description_id = id.unwrap_or_else(use_id);
    if let Some(labelable) = labelable {
        let listed = description_id.clone();
        let removed = description_id.clone();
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

#[component]
pub fn FieldError(
    #[prop(optional)] matching: ErrorMatch,
    #[prop(into, optional)] id: Option<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(optional)] children: Option<ChildrenFn>,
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

fn state_of(field: Option<FieldContext>) -> FieldState {
    let state = field.map(FieldContext::state);
    state.unwrap_or_default()
}

pub(crate) fn control_state_of(field: Option<FieldContext>, is_disabled: bool) -> FieldState {
    let state = state_of(field);
    FieldState {
        disabled: is_disabled,
        ..state
    }
}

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

fn custom_message_of(control: &HtmlInputElement) -> String {
    let state = control.validity();
    let has_custom = state.custom_error();
    if !has_custom {
        return String::new();
    }
    let message = control.validation_message();
    message.unwrap_or_default()
}

fn normalized_lines(message: &str) -> String {
    let joined = message.replace("\r\n", "\n");
    joined.replace('\r', "\n")
}

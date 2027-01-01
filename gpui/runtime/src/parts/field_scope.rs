//! What a `Field` and the control inside it tell each other: whether the value is right, touched,
//! changed or filled. The rules are the ones of `ndekoui_core::field`.

use std::rc::Rc;

use gpui::{App, Window};
pub use ndekoui_core::field::{
    ControlChecks, ErrorMatch, ValidationMode, Validity, ValidityCheck, error_shows,
};
use ndekoui_core::field::{
    FieldState, Recheck, Validation, ValidityData, cleared, recheck, validate,
};

use crate::callback::Callback;
use crate::effect::{Timer, start_timeout};
use crate::look::Boxed;
use crate::state::{CopyValue, Signal, use_drop, use_hook, use_signal};

/// The errors of a value, none when it is right.
pub type Validate = Callback<String, Vec<String>>;

#[derive(Clone, Default)]
pub struct FieldSettings {
    pub is_disabled: bool,
    pub is_invalid: bool,
    pub mode: ValidationMode,
    pub debounce_ms: u32,
    pub validate: Option<Validate>,
}

type ReadChecks = Rc<dyn Fn(&str) -> ControlChecks>;

#[derive(Clone, Copy)]
pub struct FieldScope {
    settings: CopyValue<FieldSettings>,
    touched: Signal<bool>,
    dirty: Signal<bool>,
    filled: Signal<bool>,
    focused: Signal<bool>,
    has_been_dirty: CopyValue<bool>,
    validity: Signal<ValidityData>,
    checks: CopyValue<Option<ReadChecks>>,
    timer: CopyValue<Option<Timer>>,
}

fn write_if_changed(signal: Signal<bool>, value: bool) {
    let is_same = *signal.peek() == value;
    if !is_same {
        signal.set(value);
    }
}

#[track_caller]
pub fn use_field_scope(window: &mut Window, cx: &mut App, settings: FieldSettings) -> FieldScope {
    let first_settings = settings.clone();
    let scope = FieldScope {
        settings: use_hook(window, cx, || CopyValue::new(first_settings)),
        touched: use_signal(window, cx, || false),
        dirty: use_signal(window, cx, || false),
        filled: use_signal(window, cx, || false),
        focused: use_signal(window, cx, || false),
        has_been_dirty: use_hook(window, cx, || CopyValue::new(false)),
        validity: use_signal(window, cx, ValidityData::default),
        checks: use_hook(window, cx, || CopyValue::new(None)),
        timer: use_hook(window, cx, || CopyValue::new(None)),
    };
    scope.settings.set(settings);
    use_drop(window, cx, move || scope.stop_waiting());
    scope
}

impl FieldScope {
    pub fn state(self) -> FieldState {
        let settings = self.settings.peek();
        let validated = self.validity.read().validity.valid;
        let valid = FieldState::validity_of(settings.is_invalid, settings.is_disabled, validated);
        FieldState {
            disabled: settings.is_disabled,
            touched: self.touched.get(),
            dirty: self.dirty.get(),
            valid,
            filled: self.filled.get(),
            focused: self.focused.get(),
        }
    }

    pub fn is_disabled(self) -> bool {
        self.settings.peek().is_disabled
    }

    pub fn validity(self) -> ValidityData {
        self.validity.get()
    }

    /// The control calls this on each draw. `value` is what it shows on the first one.
    pub fn register(self, value: &str, checks: impl Fn(&str) -> ControlChecks + 'static) {
        self.checks.set(Some(Rc::new(checks)));
        let has_initial_value = self.validity.peek().initial_value.is_some();
        if has_initial_value {
            return;
        }
        self.validity
            .with_mut(|data| data.initial_value = Some(value.to_string()));
        self.show(value);
    }

    /// A value that the control was given, not typed.
    pub fn show(self, value: &str) {
        let is_filled = !value.is_empty();
        write_if_changed(self.filled, is_filled);
        let is_dirty = self.validity.peek().is_dirty(value);
        if is_dirty {
            self.has_been_dirty.set(true);
        }
        write_if_changed(self.dirty, is_dirty);
    }

    pub fn focus(self) {
        write_if_changed(self.focused, true);
    }

    pub fn blur(self, value: &str) {
        write_if_changed(self.touched, true);
        write_if_changed(self.focused, false);
        let validates = self.settings.peek().mode.validates_on_blur();
        if validates {
            self.commit(value);
        }
    }

    /// Enter in a text field.
    pub fn enter(self, value: &str) {
        write_if_changed(self.touched, true);
        self.commit(value);
    }

    pub fn change(self, value: &str) {
        self.show(value);
        self.stop_waiting();
        let mode = self.settings.peek().mode;
        let debounce_ms = self.settings.peek().debounce_ms;
        let validates_now = mode.validates_on_change();
        if !validates_now {
            self.recheck(value);
            return;
        }
        let is_filled = !value.is_empty();
        let waits = is_filled && debounce_ms > 0;
        if !waits {
            self.commit(value);
            return;
        }
        let value = value.to_string();
        let timer = start_timeout(move || self.commit(&value), u64::from(debounce_ms));
        self.timer.set(Some(timer));
    }

    pub fn commit(self, value: &str) {
        self.stop_waiting();
        let checks = self.checks_of(value);
        let has_been_dirty = *self.has_been_dirty.peek();
        let settings = self.settings.peek().clone();
        let validates_on_change = settings.mode.validates_on_change();
        let validation = validate(checks.as_ref(), has_been_dirty, validates_on_change, || {
            errors_of(settings.validate.as_ref(), value)
        });
        self.publish(validation, value);
    }

    fn recheck(self, value: &str) {
        let Some(checks) = self.checks_of(value) else {
            return;
        };
        let settings = self.settings.peek().clone();
        let validated = self.validity.peek().validity.valid;
        let valid = FieldState::validity_of(settings.is_invalid, settings.is_disabled, validated);
        match recheck(valid, checks.validity) {
            Recheck::Keep => {}
            Recheck::Clear => self.publish(cleared(Some(&checks)), value),
            Recheck::Validate => self.commit(value),
        }
    }

    fn checks_of(self, value: &str) -> Option<ControlChecks> {
        let checks = self.checks.peek().clone();
        checks.map(|checks| checks(value))
    }

    fn publish(self, validation: Validation, value: &str) {
        let published = self
            .validity
            .peek()
            .published(validation, Some(value.to_string()));
        self.validity.set(published);
    }

    fn stop_waiting(self) {
        let started = self.timer.peek().as_ref().copied();
        if let Some(timer) = started {
            timer.clear();
        }
    }
}

fn errors_of(validate: Option<&Validate>, value: &str) -> Vec<String> {
    let Some(validate) = validate else {
        return Vec::new();
    };
    validate.call(value.to_string())
}

/// The marks that Dioxus writes as `data-disabled`, `data-invalid` and so on.
pub fn mark_field(element: Boxed, state: FieldState) -> Boxed {
    element
        .data("disabled", state.disabled)
        .data("touched", state.touched)
        .data("dirty", state.dirty)
        .data("valid", state.valid == Some(true))
        .data("invalid", state.valid == Some(false))
        .data("filled", state.filled)
        .data("focused", state.focused)
}

//! The headless field: Base UI's `Field`, for Dioxus. It ties a label,
//! descriptions and errors together with ids, and shows the field's state
//! on each of them as data attributes.
//!
//! ```ignore
//! use ndekoui_dioxus::field::{ErrorMatch, Field, FieldDescription, FieldError, FieldLabel};
//!
//! rsx! {
//!     Field { invalid: true,
//!         FieldLabel { "Workspace URL" }
//!         FieldDescription { "Letters, numbers and dashes." }
//!         FieldError { matching: ErrorMatch::Always, "Use letters, numbers and dashes only." }
//!     }
//! }
//! ```

use dioxus::prelude::*;
use ndekoui_core::field::{FieldState, ValidityData, error_shows};

use crate::id::use_id;
use crate::labelable::Labelable;
use crate::motion::use_transition_status;

pub use ndekoui_core::field::{ErrorMatch, ValidityCheck};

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

/// What a field tells its parts.
#[derive(Clone, Copy)]
pub(crate) struct FieldContext {
    invalid: Memo<bool>,
    disabled: Memo<bool>,
    touched: Signal<bool>,
    dirty: Signal<bool>,
    filled: Signal<bool>,
    focused: Signal<bool>,
    validity_data: Signal<ValidityData>,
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
    let field = use_context_provider(|| FieldContext {
        invalid: invalid_now,
        disabled: disabled_now,
        touched: Signal::new(false),
        dirty: Signal::new(false),
        filled: Signal::new(false),
        focused: Signal::new(false),
        validity_data: Signal::new(ValidityData::default()),
    });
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

/// Base UI's `Field.Description`: a `<p>` that describes the field's
/// control through its `aria-describedby`, with the field's state
/// attributes. Other attributes reach the `<p>` through `attributes`.
#[component]
pub fn FieldDescription(
    /// `id`, in place of the one the part makes.
    #[props(into)]
    id: Option<String>,
    /// The classes of the `<p>`.
    #[props(into)]
    class: Option<String>,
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

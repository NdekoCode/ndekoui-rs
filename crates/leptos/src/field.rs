//! The headless field: Base UI's `Field`, for Leptos. It ties a label,
//! descriptions and errors together with ids, and shows the field's state
//! on each of them as data attributes.
//!
//! ```ignore
//! use ndekoui_leptos::field::{ErrorMatch, Field, FieldDescription, FieldError, FieldLabel};
//!
//! view! {
//!     <Field invalid=true>
//!         <FieldLabel>"Workspace URL"</FieldLabel>
//!         <FieldDescription>"Letters, numbers and dashes."</FieldDescription>
//!         <FieldError matching=ErrorMatch::Always>"Use letters, numbers and dashes only."</FieldError>
//!     </Field>
//! }
//! ```

use leptos::context::Provider;
use leptos::ev;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use ndekoui_core::field::{FieldState, ValidityData, error_shows};
use web_sys::Element;

use crate::id::use_id;
use crate::labelable::Labelable;
use crate::motion::use_transition_status;

pub use ndekoui_core::field::{ErrorMatch, ValidityCheck};

/// The elements a click on a label leaves alone.
const INTERACTIVE: &str = "button,input,select,textarea";

/// What a field tells its parts.
#[derive(Clone, Copy)]
pub(crate) struct FieldContext {
    invalid: Signal<bool>,
    disabled: Signal<bool>,
    touched: RwSignal<bool>,
    dirty: RwSignal<bool>,
    filled: RwSignal<bool>,
    focused: RwSignal<bool>,
    validity_data: RwSignal<ValidityData>,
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
        touched: RwSignal::new(false),
        dirty: RwSignal::new(false),
        filled: RwSignal::new(false),
        focused: RwSignal::new(false),
        validity_data: RwSignal::new(ValidityData::default()),
    };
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

/// Base UI's `Field.Description`: a `<p>` that describes the field's
/// control through its `aria-describedby`, with the field's state
/// attributes. Other attributes reach the `<p>` through `attr:`.
#[component]
pub fn FieldDescription(
    /// `id`, in place of the one the part makes.
    #[prop(into, optional)]
    id: Option<String>,
    /// The classes of the `<p>`.
    #[prop(into, optional)]
    class: MaybeProp<String>,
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

    view! {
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
    }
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

//! The headless OTP field: Base UI's `OTPField`, for Dioxus. A group of
//! one-character inputs, the slots, that fill one code, beside a hidden
//! input that holds the code for a form and for the browser's one-time-code
//! autofill.
//!
//! ```ignore
//! use ndekoui_dioxus::otp_field::{OtpField, OtpFieldInput};
//!
//! rsx! {
//!     OtpField { length: 4,
//!         OtpFieldInput {}
//!         OtpFieldInput { aria_label: "Character 2 of 4" }
//!         OtpFieldInput { aria_label: "Character 3 of 4" }
//!         OtpFieldInput { aria_label: "Character 4 of 4" }
//!     }
//! }
//! ```
//!
//! Typing moves on to the next slot, Backspace back, and the arrows, Home
//! and End move between the slots. Inside a field, the first slot takes the
//! id its label points at, and the field validates the code. The slots take
//! their place in the order they are drawn in. Scripts move the focus and
//! the selection, since Dioxus desktop and mobile run Rust outside the
//! webview.

use dioxus::prelude::*;
use ndekoui_core::field::FieldState;
use ndekoui_core::otp_field::{
    Normalize, OtpCommit, OtpKey, OtpKeyPress, OtpReason, OtpRules, OtpState, active_index, commit,
    completes, focus_target, key_down, normalized, normalized_with_details, slot_id, slot_value,
};
use serde::Deserialize;

use crate::checkable::hidden_input_style;
use crate::field::{FieldContext, control_state_of};
use crate::labelable::{Labelable, use_labelable_id};

pub use ndekoui_core::otp_field::OtpValidation;

const AUTOCOMPLETE_OFF: &str = "off";
const ONE_TIME_CODE: &str = "one-time-code";
const PASSWORD: &str = "password";
const TEXT: &str = "text";
const NEXT: &str = "next";
const DONE: &str = "done";
const HIDDEN_INPUT_SUFFIX: &str = "-hidden-input";

/// Focuses the slot whose id arrives and selects its text.
const FOCUS_SLOT: &str = r#"
const slotId = await dioxus.recv();
const slot = document.getElementById(slotId);
if (slot) {
  slot.focus();
  slot.select();
}
"#;

/// Shows the text that arrives in the input whose id arrives, and selects
/// it when asked.
const SHOW_TEXT: &str = r#"
const [inputId, text, selects] = await dioxus.recv();
const input = document.getElementById(inputId);
if (input) {
  if (input.value !== text) {
    input.value = text;
  }
  if (selects) {
    input.select();
  }
}
"#;

/// Answers whether the focus stays among the slots around the slot whose
/// id arrives, once the blur that sent it has given the focus away.
const KEEPS_FOCUS: &str = r#"
const slotId = await dioxus.recv();
await new Promise((resolve) => setTimeout(resolve, 0));
const slot = document.getElementById(slotId);
const group = slot ? slot.closest('[role="group"]') : null;
dioxus.send(Boolean(group && group.contains(document.activeElement)));
"#;

/// Answers how the page around the slot whose id arrives writes, and on
/// which system it runs.
const SURROUNDINGS: &str = r#"
const slotId = await dioxus.recv();
const slot = document.getElementById(slotId);
const found = slot ? slot.closest("[dir]") : null;
dioxus.send({
  rtl: Boolean(found && found.getAttribute("dir") === "rtl"),
  android: /android/i.test(navigator.userAgent),
});
"#;

/// Sends the form the hidden input whose id arrives belongs to, or the one
/// whose id arrives next.
const REQUEST_SUBMIT: &str = r#"
const [inputId, formId] = await dioxus.recv();
const named = formId ? document.getElementById(formId) : null;
const input = document.getElementById(inputId);
const form = named && named.tagName === "FORM" ? named : input ? input.form : null;
if (form && typeof form.requestSubmit === "function") {
  form.requestSubmit();
}
"#;

/// How the page around the field writes, and where it runs.
#[derive(Clone, Copy, Default, Deserialize)]
struct Surroundings {
    rtl: bool,
    android: bool,
}

/// How the field reads typed text and what it tells its caller, as its
/// caller last rendered it.
#[derive(Clone, Copy)]
struct Settings {
    length: usize,
    validation: OtpValidation,
    normalize: Option<Callback<String, String>>,
    disabled: bool,
    read_only: bool,
    auto_submit: bool,
    on_value_change: Option<EventHandler<String>>,
    on_value_complete: Option<EventHandler<String>>,
    on_value_invalid: Option<EventHandler<String>>,
}

/// What the field tells its slots.
#[derive(Clone, Copy)]
struct OtpContext {
    settings: CopyValue<Settings>,
    code: Memo<String>,
    held: Signal<String>,
    id: Signal<String>,
    autocomplete: Signal<String>,
    input_mode: Signal<Option<String>>,
    mask: Signal<bool>,
    required: Signal<bool>,
    form: Signal<Option<String>>,
    focused: Signal<bool>,
    focused_index: Signal<usize>,
    labelled_by: Signal<Option<String>>,
    field: Option<FieldContext>,
    surroundings: Signal<Surroundings>,
    next_slot: CopyValue<usize>,
    slot_count: CopyValue<usize>,
    pending_focus: CopyValue<Option<(usize, String)>>,
    pending_complete: CopyValue<Option<String>>,
}

impl OtpContext {
    fn settings(self) -> Settings {
        *self.settings.peek()
    }

    /// The field's state, as its parts show it.
    fn state(self) -> OtpState {
        let settings = self.settings();
        let code = self.code.read();
        let count = code.chars().count();
        OtpState {
            complete: count == settings.length,
            disabled: settings.disabled,
            filled: !code.is_empty(),
            focused: *self.focused.read(),
            read_only: settings.read_only,
            required: *self.required.read(),
        }
    }

    /// The state of the field around the OTP field, if any.
    fn field_state(self) -> FieldState {
        let settings = self.settings();
        control_state_of(self.field, settings.disabled)
    }

    /// The rules the slots follow, for `run`.
    fn with_rules<T>(self, run: impl FnOnce(OtpRules) -> T) -> T {
        let settings = self.settings();
        with_normalize(settings.normalize, |normalize| {
            let rules = OtpRules {
                length: settings.length,
                validation: settings.validation,
                normalize,
            };
            run(rules)
        })
    }

    /// The code as it stands now.
    fn code_now(self) -> String {
        self.code.peek().clone()
    }

    /// The id of slot `index`.
    fn slot_id_of(self, index: usize) -> String {
        let id = self.id.peek().clone();
        slot_id(&id, index)
    }

    /// Base UI's `setValue`: makes `next` the code, and gives it back when
    /// it changed. A typed or pasted code that fills every slot completes
    /// once it shows.
    fn set_code(self, next: &str, reason: OtpReason) -> Option<String> {
        let normalized_code = self
            .with_rules(|rules| normalized(next, rules.length, rules.validation, rules.normalize));
        let current = self.code_now();
        let settings = self.settings();
        let does_complete = completes(&normalized_code, &current, settings.length, reason);
        let is_same = normalized_code == current;
        if is_same {
            if does_complete {
                self.complete(normalized_code);
            }
            return None;
        }
        if let Some(handler) = settings.on_value_change {
            handler.call(normalized_code.clone());
        }
        let mut held = self.held;
        held.set(normalized_code.clone());
        let fills = normalized_code.chars().count() == settings.length;
        let mut pending_complete = self.pending_complete;
        if does_complete {
            let waiting = normalized_code.clone();
            pending_complete.set(Some(waiting));
        } else if !fills {
            pending_complete.set(None);
        }
        Some(normalized_code)
    }

    /// Runs the caller's completion, and sends the form with `auto_submit`.
    fn complete(self, code: String) {
        let settings = self.settings();
        if let Some(handler) = settings.on_value_complete {
            handler.call(code);
        }
        if settings.auto_submit {
            let id = self.id.peek().clone();
            let hidden_id = hidden_id_of(&id);
            let form_id = self.form.peek().clone();
            let script = document::eval(REQUEST_SUBMIT);
            let _ = script.send((hidden_id, form_id));
        }
    }

    /// Focuses slot `index`, kept within the slots, and selects its text.
    fn focus_slot(self, index: usize) {
        let count = *self.slot_count.peek();
        let last = count.saturating_sub(1);
        let target = index.min(last);
        let target_id = self.slot_id_of(target);
        let script = document::eval(FOCUS_SLOT);
        let _ = script.send(target_id);
    }

    /// Focuses slot `index` once the code `code` shows.
    fn queue_focus(self, index: usize, code: String) {
        let mut pending_focus = self.pending_focus;
        pending_focus.set(Some((index, code)));
    }

    /// What follows a new code: the field's dirty state and validation,
    /// then the focus and the completion that waited for it.
    fn follow_code(self, code: &str) {
        if let Some(field) = self.field {
            let is_dirty = field.is_dirty_value(code);
            field.set_dirty(is_dirty);
            let given = code.to_string();
            field.change(given);
        }
        let mut pending_focus = self.pending_focus;
        let waiting_focus = pending_focus.write().take();
        if let Some((index, waited)) = waiting_focus {
            let shows = waited == code;
            if shows {
                self.focus_slot(index);
            }
        }
        let mut pending_complete = self.pending_complete;
        let waiting_complete = pending_complete.write().take();
        if let Some(waited) = waiting_complete {
            let shows = waited == code;
            if shows {
                self.complete(waited);
            }
        }
    }

    /// Base UI's `handleInputFocus`: a slot past the code sends the focus
    /// to the code's end, else it takes the tab stop and selects its text.
    fn slot_focused(self, index: usize) {
        let code = self.code_now();
        let count = code.chars().count();
        let settings = self.settings();
        let moved = focus_target(index, count, settings.length);
        if let Some(target) = moved {
            self.focus_slot(target);
            return;
        }
        let mut focused_index = self.focused_index;
        focused_index.set(index);
        let slot = self.slot_id_of(index);
        let shown = slot_value(&code, index);
        let script = document::eval(SHOW_TEXT);
        let _ = script.send((slot, shown, true));
    }

    /// Base UI's `handleInputBlur`: leaving the field marks it touched,
    /// and validates it with `ValidationMode::OnBlur`.
    async fn slot_blurred(self, index: usize) {
        let slot = self.slot_id_of(index);
        let script = document::eval(KEEPS_FOCUS);
        let sent = script.send(slot);
        if sent.is_err() {
            return;
        }
        let answer = script.join::<bool>().await;
        let stays = answer.unwrap_or(false);
        if stays {
            return;
        }
        let mut focused = self.focused;
        focused.set(false);
        let Some(field) = self.field else {
            return;
        };
        field.set_touched(true);
        field.set_focused(false);
        let validates = field.validates_on_blur();
        if validates {
            let code = self.code_now();
            field.commit(code);
        }
    }

    /// Takes the focus for the field, unless it is disabled.
    fn take_focus(self) {
        let settings = self.settings();
        if settings.disabled {
            return;
        }
        let mut focused = self.focused;
        focused.set(true);
        if let Some(field) = self.field {
            field.set_focused(true);
        }
    }

    fn report_invalid(self, raw: String) {
        let settings = self.settings();
        let Some(handler) = settings.on_value_invalid else {
            return;
        };
        handler.call(raw);
    }

    /// The text the browser put in the hidden input, as autofill does.
    fn autofilled(self, raw: String) {
        let settings = self.settings();
        if settings.disabled || settings.read_only {
            return;
        }
        let (written, rejected) = self.with_rules(|rules| {
            normalized_with_details(&raw, rules.length, rules.validation, rules.normalize)
        });
        if rejected {
            self.report_invalid(raw);
        }
        let committed = self.set_code(&written, OtpReason::Typed);
        let Some(committed) = committed else {
            return;
        };
        let count = committed.chars().count();
        let has_code = count > 0;
        if has_code {
            let last = count - 1;
            self.queue_focus(last, committed);
        }
    }

    /// What slot `index` makes of the text `raw` typed or pasted in it.
    /// Gives whether the slot selects its text once it shows the code
    /// again, as it does when it refused the text.
    fn commit_text(self, index: usize, raw: String, reason: OtpReason) -> bool {
        let is_paste = reason == OtpReason::Pasted;
        let code = self.code_now();
        let (outcome, rejected) =
            self.with_rules(|rules| commit(&raw, is_paste, &code, index, rules));
        if rejected {
            self.report_invalid(raw);
        }
        match outcome {
            OtpCommit::Keep => false,
            OtpCommit::Clear { code: next } => {
                let _ = self.set_code(&next, OtpReason::Cleared);
                false
            }
            OtpCommit::Restore => true,
            OtpCommit::Write { code: next, focus } => {
                let committed = self.set_code(&next, reason);
                if let Some(committed) = committed {
                    self.queue_focus(focus, committed);
                }
                false
            }
        }
    }
}

/// Base UI's `OTPField.Root`: a `<div role="group">` around the slots,
/// beside a hidden `<input>` that holds the code. `value` makes the field
/// show the caller's code, and `default_value` gives the code it starts
/// with. Other attributes reach the `<div>` through `attributes`.
#[component]
pub fn OtpField(
    /// The number of slots, which the code fills.
    length: usize,
    /// The id of the first slot, which a label points at, in place of the
    /// one the part or its field makes.
    #[props(into)]
    id: Option<String>,
    /// The code, held by the caller.
    #[props(into)]
    value: Option<String>,
    /// The code the field starts with, when the caller does not hold it.
    #[props(into)]
    default_value: Option<String>,
    /// The characters the slots take.
    #[props(default)]
    validation_type: OtpValidation,
    /// The caller's clean-up of typed text, such as upper-casing it, before
    /// the field keeps the characters it takes.
    normalize_value: Option<Callback<String, String>>,
    /// The `inputmode` of the slots, in place of the one the validation
    /// asks for.
    #[props(into)]
    input_mode: Option<String>,
    /// The first slot's and the hidden input's `autocomplete`.
    #[props(into)]
    autocomplete: Option<String>,
    /// Whether the slots hide their characters, as a password does.
    #[props(default)]
    mask: bool,
    /// Whether the field ignores the user.
    #[props(default)]
    disabled: bool,
    /// Whether the field shows its code without letting the user change it.
    #[props(default)]
    read_only: bool,
    /// Whether a form needs the code.
    #[props(default)]
    required: bool,
    /// The name of the hidden input, for a form.
    #[props(into)]
    name: Option<String>,
    /// The id of the form the field belongs to, when it is not inside it.
    #[props(into)]
    form: Option<String>,
    /// Whether a completed code sends its form.
    #[props(default)]
    auto_submit: bool,
    /// Runs with the new code each time the user changes it.
    on_value_change: Option<EventHandler<String>>,
    /// Runs with the code once the user fills every slot.
    on_value_complete: Option<EventHandler<String>>,
    /// Runs with the text the user typed or pasted when the field refused
    /// some of its characters.
    on_value_invalid: Option<EventHandler<String>>,
    /// The ids of the elements that name the field, in place of its label.
    #[props(into)]
    aria_labelledby: Option<String>,
    /// The ids of the elements that describe the field, before those of
    /// its field's descriptions and errors.
    #[props(into)]
    aria_describedby: Option<String>,
    /// The classes of the `<div>`.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    /// The slots and their separators.
    children: Element,
) -> Element {
    let field = FieldContext::use_around();
    let labelable = Labelable::use_around();
    let chosen_id = use_labelable_id(id);
    let field_disabled = field.is_some_and(FieldContext::is_disabled);
    let is_disabled = field_disabled || disabled;
    let current_settings = Settings {
        length,
        validation: validation_type,
        normalize: normalize_value,
        disabled: is_disabled,
        read_only,
        auto_submit,
        on_value_change,
        on_value_complete,
        on_value_invalid,
    };
    let mut settings = use_hook(|| CopyValue::new(current_settings));
    settings.set(current_settings);
    let starting_code = default_value.clone().unwrap_or_default();
    let held = use_signal(|| starting_code);
    let code = use_memo(use_reactive(
        (&value, &length, &validation_type),
        move |(value, length, validation)| {
            let raw = value.unwrap_or_else(|| held.cloned());
            let normalize = settings.peek().normalize;
            with_normalize(normalize, |normalize| {
                normalized(&raw, length, validation, normalize)
            })
        },
    ));
    let field_label = labelable.and_then(Labelable::label_id);
    let labelled_by = aria_labelledby.clone().or(field_label);
    let has_own_labelled_by = aria_labelledby.is_some();
    let input_labelled_by = labelled_by.clone().filter(|_| !has_own_labelled_by);
    let described_by = match labelable {
        Some(labelable) => labelable.described_by(aria_describedby.as_deref()),
        None => aria_describedby.clone(),
    };
    let chosen_autocomplete = autocomplete.unwrap_or_else(|| ONE_TIME_CODE.to_string());
    let asked_mode = validation_type.input_mode().map(String::from);
    let chosen_input_mode = input_mode.or(asked_mode);
    let starting_count = code.peek().chars().count();
    let starting_focus = starting_count.min(length.saturating_sub(1));
    let mut id_signal = use_signal(|| chosen_id.clone());
    let mut autocomplete_signal = use_signal(|| chosen_autocomplete.clone());
    let mut input_mode_signal = use_signal(|| chosen_input_mode.clone());
    let mut mask_signal = use_signal(|| mask);
    let mut required_signal = use_signal(|| required);
    let mut form_signal = use_signal(|| form.clone());
    let mut labelled_by_signal = use_signal(|| input_labelled_by.clone());
    write_if_changed(&mut id_signal, chosen_id.clone());
    write_if_changed(&mut autocomplete_signal, chosen_autocomplete.clone());
    write_if_changed(&mut input_mode_signal, chosen_input_mode.clone());
    write_if_changed(&mut mask_signal, mask);
    write_if_changed(&mut required_signal, required);
    write_if_changed(&mut form_signal, form.clone());
    write_if_changed(&mut labelled_by_signal, input_labelled_by);
    let surroundings = use_signal(Surroundings::default);
    let context = use_context_provider(|| OtpContext {
        settings,
        code,
        held,
        id: id_signal,
        autocomplete: autocomplete_signal,
        input_mode: input_mode_signal,
        mask: mask_signal,
        required: required_signal,
        form: form_signal,
        focused: Signal::new(false),
        focused_index: Signal::new(starting_focus),
        labelled_by: labelled_by_signal,
        field,
        surroundings,
        next_slot: CopyValue::new(0),
        slot_count: CopyValue::new(0),
        pending_focus: CopyValue::new(None),
        pending_complete: CopyValue::new(None),
    });
    let state = context.state();
    let field_state = context.field_state();
    let hidden_id = hidden_id_of(&chosen_id);
    use_field_join(field, context, hidden_id.clone());
    use_surroundings(context, chosen_id.clone());
    let mut previous_code = use_hook(|| CopyValue::new(None::<String>));
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let current = code();
        let before = previous_code.peek().clone();
        previous_code.set(Some(current.clone()));
        let has_changed = before.is_some_and(|before| before != current);
        if has_changed {
            context.follow_code(&current);
        }
    });

    // The browser may leave text the code refused in the hidden input, so
    // it shows the code again once the code settles.
    let mut hidden_resync = use_signal(|| 0_u32);
    use_effect(move || {
        let asked = hidden_resync();
        let is_asked = asked > 0;
        if !is_asked {
            return;
        }
        let id = context.id.peek().clone();
        let input_id = hidden_id_of(&id);
        let shown = context.code_now();
        let script = document::eval(SHOW_TEXT);
        let _ = script.send((input_id, shown, false));
    });

    let has_slots = length > 0;
    let hidden_style = hidden_input_style(name.is_some());
    let code_pattern = validation_type.code_pattern(length);
    let hidden_input = move |event: FormEvent| {
        let raw = event.value();
        context.autofilled(raw);
        let asked = *hidden_resync.peek();
        hidden_resync.set(asked + 1);
    };
    let shown_code = code();

    rsx! {
        div {
            role: "group",
            "aria-labelledby": labelled_by,
            "aria-describedby": described_by,
            "data-complete": state.data_complete(),
            "data-disabled": state.data_disabled(),
            "data-filled": state.data_filled(),
            "data-focused": state.data_focused(),
            "data-readonly": state.data_readonly(),
            "data-required": state.data_required(),
            "data-touched": field_state.data_touched(),
            "data-dirty": field_state.data_dirty(),
            "data-valid": field_state.data_valid(),
            "data-invalid": field_state.data_invalid(),
            class,
            ..attributes,
            {children}
        }
        if has_slots {
            input {
                r#type: TEXT,
                id: hidden_id,
                form,
                name,
                value: shown_code,
                "autocomplete": chosen_autocomplete,
                "inputmode": chosen_input_mode,
                minlength: length,
                maxlength: length,
                pattern: code_pattern,
                disabled: is_disabled,
                readonly: read_only,
                required,
                "aria-hidden": "true",
                tabindex: "-1",
                style: hidden_style,
                onfocus: move |_| context.focus_slot(0),
                oninput: hidden_input,
            }
        }
    }
}

/// Base UI's `OTPField.Input`: one slot, an `<input>` that holds one
/// character of the code. The first slot takes the field's label; name
/// the others with `aria_label`. Other attributes reach the `<input>`
/// through `attributes`.
#[component]
pub fn OtpFieldInput(
    /// The slot's name, such as "Character 2 of 4", for every slot but the
    /// first, which its label names.
    #[props(into)]
    aria_label: Option<String>,
    /// The ids of the elements that name the slot, in place of the field's
    /// label.
    #[props(into)]
    aria_labelledby: Option<String>,
    /// The classes of the `<input>`.
    #[props(into)]
    class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let context = use_context::<OtpContext>();
    let index = use_hook(move || {
        let mut next_slot = context.next_slot;
        let mut slot_count = context.slot_count;
        let taken = *next_slot.peek();
        next_slot.set(taken + 1);
        slot_count.set(taken + 1);
        taken
    });
    let mut composing = use_signal(|| None::<String>);
    // The browser shows what the user typed, even text the code refused, so
    // the slot shows its character again once the code settles.
    let mut resync = use_signal(|| 0_u32);
    let mut selects_on_resync = use_hook(|| CopyValue::new(false));
    use_effect(move || {
        let asked = resync();
        let is_asked = asked > 0;
        if !is_asked {
            return;
        }
        let selects = *selects_on_resync.peek();
        let code = context.code_now();
        let shown = slot_value(&code, index);
        let slot = context.slot_id_of(index);
        let script = document::eval(SHOW_TEXT);
        let _ = script.send((slot, shown, selects));
    });
    let mut show_code_again = move |selects: bool| {
        selects_on_resync.set(selects);
        let asked = *resync.peek();
        resync.set(asked + 1);
    };
    let code = context.code.read().clone();
    let slot = slot_value(&code, index);
    let state = context.state().of_slot(&code, index);
    let field_state = context.field_state();
    let settings = context.settings();
    let length = settings.length;
    let is_first = index == 0;
    let id = slot_id(&context.id.read(), index);
    let autocomplete = if is_first {
        context.autocomplete.read().clone()
    } else {
        AUTOCOMPLETE_OFF.to_string()
    };
    let is_masked = *context.mask.read();
    let input_type = input_type_of(is_masked);
    let enter_key_hint = enter_key_hint_of(index, length);
    let max_length = is_first.then_some(length);
    let is_focused = *context.focused.read();
    let focused_index = *context.focused_index.read();
    let count = code.chars().count();
    let active = active_index(is_focused, focused_index, count, length);
    let holds_tab_stop = active == index;
    let tab_index = tab_index_of(holds_tab_stop);
    let pattern = settings.validation.slot_pattern();
    let own_label = aria_label.filter(|_| !is_first);
    let has_own_label = own_label.is_some();
    let inherited = aria_labelledby.or_else(|| context.labelled_by.read().clone());
    let labelled_by = inherited.filter(|_| !has_own_label);
    let aria_invalid = field_state.aria_invalid(settings.disabled);
    let shown = composing.read().clone().unwrap_or(slot);
    let input_mode = context.input_mode.read().clone();
    let form = context.form.read().clone();
    let required = *context.required.read();

    let mouse_down = move |event: MouseEvent| {
        let settings = context.settings();
        if settings.disabled {
            return;
        }
        event.prevent_default();
        context.focus_slot(index);
    };
    let focus = move |_: FocusEvent| {
        let settings = context.settings();
        if settings.disabled {
            return;
        }
        context.take_focus();
        context.slot_focused(index);
    };
    let blur = move |_: FocusEvent| {
        spawn(async move {
            context.slot_blurred(index).await;
        });
    };
    let composition_start = move |_: CompositionEvent| {
        let surroundings = *context.surroundings.peek();
        if surroundings.android {
            return;
        }
        let code = context.code_now();
        let current = slot_value(&code, index);
        composing.set(Some(current));
    };
    let composition_end = move |_: CompositionEvent| {
        let composed = composing.peek().clone();
        let Some(composed) = composed else {
            return;
        };
        composing.set(None);
        let settings = context.settings();
        let ignores = settings.disabled || settings.read_only;
        if ignores {
            show_code_again(false);
            return;
        }
        let selects = context.commit_text(index, composed, OtpReason::Typed);
        show_code_again(selects);
    };
    let input = move |event: FormEvent| {
        let typed = event.value();
        let settings = context.settings();
        let ignores = settings.disabled || settings.read_only;
        if ignores {
            show_code_again(false);
            return;
        }
        let is_composing = composing.peek().is_some();
        if is_composing {
            composing.set(Some(typed));
            return;
        }
        let selects = context.commit_text(index, typed, OtpReason::Typed);
        show_code_again(selects);
    };
    let key = move |event: KeyboardEvent| {
        let settings = context.settings();
        let is_composing = composing.peek().is_some();
        let ignores = settings.disabled || is_composing;
        if ignores {
            return;
        }
        let code = context.code_now();
        let modifiers = event.modifiers();
        let holds_command = modifiers.ctrl() || modifiers.meta();
        let holds_alt = modifiers.alt();
        let to_the_end = holds_command && !holds_alt;
        let key_name = event.key().to_string();
        let surroundings = *context.surroundings.peek();
        let press = OtpKeyPress {
            key: &key_name,
            to_the_end,
            rtl: surroundings.rtl,
            index,
            length: settings.length,
            code: &code,
            // A slot selects its text whenever it takes the focus.
            selects_all: true,
            read_only: settings.read_only,
        };
        let action = key_down(press);
        match action {
            OtpKey::Ignore => {}
            OtpKey::Stop => stop(&event),
            OtpKey::Focus(target) => {
                stop(&event);
                context.focus_slot(target);
            }
            OtpKey::Edit { code, focus } => {
                stop(&event);
                let committed = context.set_code(&code, OtpReason::Key);
                if let Some(committed) = committed {
                    context.queue_focus(focus, committed);
                }
            }
        }
    };

    rsx! {
        input {
            id,
            r#type: input_type,
            "inputmode": input_mode,
            "autocomplete": autocomplete,
            "autocorrect": AUTOCOMPLETE_OFF,
            "spellcheck": "false",
            "enterkeyhint": enter_key_hint,
            maxlength: max_length,
            tabindex: tab_index,
            disabled: settings.disabled,
            form,
            pattern,
            readonly: settings.read_only,
            required,
            "aria-label": own_label,
            "aria-labelledby": labelled_by,
            "aria-invalid": aria_invalid,
            value: shown,
            "data-length": length,
            "data-complete": state.data_complete(),
            "data-disabled": state.data_disabled(),
            "data-filled": state.data_filled(),
            "data-focused": state.data_focused(),
            "data-readonly": state.data_readonly(),
            "data-required": state.data_required(),
            "data-touched": field_state.data_touched(),
            "data-dirty": field_state.data_dirty(),
            "data-valid": field_state.data_valid(),
            "data-invalid": field_state.data_invalid(),
            class,
            onmousedown: mouse_down,
            onfocus: focus,
            onblur: blur,
            oncompositionstart: composition_start,
            oncompositionend: composition_end,
            oninput: input,
            onkeydown: key,
            ..attributes,
        }
    }
}

/// Makes the hidden input the field's control, which it validates, and
/// keeps the field's filled state: a hook.
fn use_field_join(field: Option<FieldContext>, context: OtpContext, hidden_id: String) {
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let Some(field) = field else {
            return;
        };
        let code = context.code.read();
        let is_filled = !code.is_empty();
        field.set_filled(is_filled);
    });
    use_hook(move || {
        let Some(field) = field else {
            return;
        };
        let starting = context.code_now();
        spawn(async move {
            field.register_control(hidden_id, starting);
        });
    });
    use_drop(move || {
        if let Some(field) = field {
            field.forget_control();
        }
    });
}

/// Reads how the page around the field writes and where it runs, once the
/// first slot is in the page: a hook.
fn use_surroundings(context: OtpContext, first_slot_id: String) {
    // Effects run once the page has the render, and never on the server.
    use_effect(move || {
        let slot = first_slot_id.clone();
        let mut surroundings = context.surroundings;
        spawn(async move {
            let script = document::eval(SURROUNDINGS);
            let sent = script.send(slot);
            if sent.is_err() {
                return;
            }
            let answer = script.join::<Surroundings>().await;
            if let Ok(found) = answer {
                surroundings.set(found);
            }
        });
    });
}

/// The id of the hidden input of the field whose first slot is `id`. It
/// keeps it when named, unlike Base UI's, since the field and the scripts
/// find the input by id.
fn hidden_id_of(id: &str) -> String {
    format!("{id}{HIDDEN_INPUT_SUFFIX}")
}

/// A slot's `type`: a password's when the field hides its characters.
fn input_type_of(is_masked: bool) -> &'static str {
    if is_masked {
        return PASSWORD;
    }
    TEXT
}

/// A slot's `enterkeyhint`: done on the last slot, next on the others.
fn enter_key_hint_of(index: usize, length: usize) -> &'static str {
    let last = length.saturating_sub(1);
    let is_last = index == last;
    if is_last {
        return DONE;
    }
    NEXT
}

/// A slot's `tabindex`: the tab stop's, or out of the tab order.
fn tab_index_of(holds_tab_stop: bool) -> &'static str {
    if holds_tab_stop {
        return "0";
    }
    "-1"
}

/// Runs `run` with the caller's clean-up of typed text, as the rules take
/// it.
fn with_normalize<T>(
    normalize: Option<Callback<String, String>>,
    run: impl FnOnce(Normalize) -> T,
) -> T {
    let Some(normalize) = normalize else {
        return run(None);
    };
    let cleaned = move |text: &str| -> String {
        let given = text.to_string();
        normalize.call(given)
    };
    run(Some(&cleaned))
}

/// Writes `next` into `signal` unless it already holds it, so readers
/// redraw only on a change.
fn write_if_changed<T: PartialEq + 'static>(signal: &mut Signal<T>, next: T) {
    let is_same = *signal.peek() == next;
    if is_same {
        return;
    }
    signal.set(next);
}

/// Base UI's `stopEvent`: the key's default action and its propagation
/// stop.
fn stop(event: &KeyboardEvent) {
    event.prevent_default();
    event.stop_propagation();
}

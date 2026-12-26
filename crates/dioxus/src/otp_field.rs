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

const FOCUS_SLOT: &str = r#"
const slotId = await dioxus.recv();
const slot = document.getElementById(slotId);
if (slot) {
  slot.focus();
  slot.select();
}
"#;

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

const KEEPS_FOCUS: &str = r#"
const slotId = await dioxus.recv();
await new Promise((resolve) => setTimeout(resolve, 0));
const slot = document.getElementById(slotId);
const group = slot ? slot.closest('[role="group"]') : null;
dioxus.send(Boolean(group && group.contains(document.activeElement)));
"#;

const SURROUNDINGS: &str = r#"
const slotId = await dioxus.recv();
const slot = document.getElementById(slotId);
const found = slot ? slot.closest("[dir]") : null;
dioxus.send({
  rtl: Boolean(found && found.getAttribute("dir") === "rtl"),
  android: /android/i.test(navigator.userAgent),
});
"#;

const REQUEST_SUBMIT: &str = r#"
const [inputId, formId] = await dioxus.recv();
const named = formId ? document.getElementById(formId) : null;
const input = document.getElementById(inputId);
const form = named && named.tagName === "FORM" ? named : input ? input.form : null;
if (form && typeof form.requestSubmit === "function") {
  form.requestSubmit();
}
"#;

#[derive(Clone, Copy, Default, Deserialize)]
struct Surroundings {
    rtl: bool,
    android: bool,
}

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

    fn field_state(self) -> FieldState {
        let settings = self.settings();
        control_state_of(self.field, settings.disabled)
    }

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

    fn code_now(self) -> String {
        self.code.peek().clone()
    }

    fn slot_id_of(self, index: usize) -> String {
        let id = self.id.peek().clone();
        slot_id(&id, index)
    }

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

    fn focus_slot(self, index: usize) {
        let count = *self.slot_count.peek();
        let last = count.saturating_sub(1);
        let target = index.min(last);
        let target_id = self.slot_id_of(target);
        let script = document::eval(FOCUS_SLOT);
        let _ = script.send(target_id);
    }

    fn queue_focus(self, index: usize, code: String) {
        let mut pending_focus = self.pending_focus;
        pending_focus.set(Some((index, code)));
    }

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

#[component]
pub fn OtpField(
    length: usize,
    #[props(into)] id: Option<String>,
    #[props(into)] value: Option<String>,
    #[props(into)] default_value: Option<String>,
    #[props(default)] validation_type: OtpValidation,
    normalize_value: Option<Callback<String, String>>,
    #[props(into)] input_mode: Option<String>,
    #[props(into)] autocomplete: Option<String>,
    #[props(default)] mask: bool,
    #[props(default)] disabled: bool,
    #[props(default)] read_only: bool,
    #[props(default)] required: bool,
    #[props(into)] name: Option<String>,
    #[props(into)] form: Option<String>,
    #[props(default)] auto_submit: bool,
    on_value_change: Option<EventHandler<String>>,
    on_value_complete: Option<EventHandler<String>>,
    on_value_invalid: Option<EventHandler<String>>,
    #[props(into)] aria_labelledby: Option<String>,
    #[props(into)] aria_describedby: Option<String>,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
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
    use_effect(move || {
        let current = code();
        let before = previous_code.peek().clone();
        previous_code.set(Some(current.clone()));
        let has_changed = before.is_some_and(|before| before != current);
        if has_changed {
            context.follow_code(&current);
        }
    });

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

#[component]
pub fn OtpFieldInput(
    #[props(into)] aria_label: Option<String>,
    #[props(into)] aria_labelledby: Option<String>,
    #[props(into)] class: Option<String>,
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
    let paste = move |event: ClipboardEvent| {
        let settings = context.settings();
        let ignores = settings.disabled || settings.read_only;
        if ignores {
            return;
        }
        let Some(pasted) = pasted_text_of(&event) else {
            return;
        };
        event.prevent_default();
        let selects = context.commit_text(index, pasted, OtpReason::Pasted);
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
            onpaste: paste,
            ..attributes,
        }
    }
}

#[cfg(target_arch = "wasm32")]
fn pasted_text_of(event: &ClipboardEvent) -> Option<String> {
    let page_event = event.downcast::<web_sys::Event>()?;
    crate::number_field::page::pasted_of(page_event)
}

#[cfg(not(target_arch = "wasm32"))]
fn pasted_text_of(_event: &ClipboardEvent) -> Option<String> {
    None
}

fn use_field_join(field: Option<FieldContext>, context: OtpContext, hidden_id: String) {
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

fn use_surroundings(context: OtpContext, first_slot_id: String) {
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

fn hidden_id_of(id: &str) -> String {
    format!("{id}{HIDDEN_INPUT_SUFFIX}")
}

fn input_type_of(is_masked: bool) -> &'static str {
    if is_masked {
        return PASSWORD;
    }
    TEXT
}

fn enter_key_hint_of(index: usize, length: usize) -> &'static str {
    let last = length.saturating_sub(1);
    let is_last = index == last;
    if is_last {
        return DONE;
    }
    NEXT
}

fn tab_index_of(holds_tab_stop: bool) -> &'static str {
    if holds_tab_stop {
        return "0";
    }
    "-1"
}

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

fn write_if_changed<T: PartialEq + 'static>(signal: &mut Signal<T>, next: T) {
    let is_same = *signal.peek() == next;
    if is_same {
        return;
    }
    signal.set(next);
}

fn stop(event: &KeyboardEvent) {
    event.prevent_default();
    event.stop_propagation();
}

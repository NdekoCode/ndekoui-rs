use std::rc::Rc;

use gpui::{FocusHandle, KeyDownEvent, Role};
use ndekoui_gpui::control;
use ndekoui_gpui::control::{
    Act, FocusEvents, Form, Held, name_from_label, use_focus_events, use_focus_handle, use_held,
};
use ndekoui_gpui::field::{ControlChecks, FieldState, Validity};
use ndekoui_gpui::field_scope::{FieldScope, mark_field};
use ndekoui_gpui::keyboard::web_key;
use ndekoui_gpui::otp_field::{
    Normalize, OtpCommit, OtpKey, OtpKeyPress, OtpReason, OtpRules, active_index, commit,
    completes, focus_target, key_down, normalized, slot_value,
};
use ndekoui_gpui::prelude::*;

pub use ndekoui_gpui::otp_field::OtpValidation;

use crate::components::lib::recipes::control_recipe;
use crate::components::ui::label::use_labelled;

const MISSING: &str = "Please fill out this field.";
const INCOMPLETE: &str = "Please match the requested format.";
const HIDDEN_LETTER: &str = "•";
const SELECTION_OPACITY: f32 = 0.25;

fn otp_field() -> Look {
    Look::new().flex().items_center().gap_2()
}

fn otp_field_input() -> Look {
    Look::new()
        .flex()
        .size_10()
        .min_w_0()
        .cursor_text()
        .items_center()
        .justify_center()
        .p_0()
        .text_size(rems(1.0))
        .line_height(relative(1.5))
        .font_weight(FontWeight::MEDIUM)
        .tabular()
        .md(|look| look.text_size(rems(1.0)))
}

fn otp_field_separator() -> Look {
    Look::new()
        .h_0p5()
        .w_2()
        .rounded_full()
        .bg(theme().foreground.opacity(0.2))
}

fn caret() -> Look {
    Look::new().h_5().w(px(1.0)).bg(theme().foreground)
}

type NormalizeValue = Callback<String, String>;

#[derive(Clone, Default)]
struct Settings {
    length: usize,
    validation: OtpValidation,
    normalize: Option<NormalizeValue>,
    is_disabled: bool,
    is_read_only: bool,
    is_required: bool,
    is_masked: bool,
    submits: bool,
    on_complete: Option<EventHandler<String>>,
    on_invalid: Option<EventHandler<String>>,
}

impl Settings {
    fn with_rules<T>(&self, run: impl FnOnce(OtpRules) -> T) -> T {
        let normalize = self.normalize.clone();
        let cleaned = normalize.map(|normalize| move |text: &str| normalize.call(text.to_string()));
        let cleaned = cleaned.as_ref();
        let normalize: Normalize = cleaned.map(|clean| clean as &dyn Fn(&str) -> String);
        run(OtpRules {
            length: self.length,
            validation: self.validation,
            normalize,
        })
    }

    fn normalized(&self, raw: &str) -> String {
        self.with_rules(|rules| normalized(raw, rules.length, rules.validation, rules.normalize))
    }

    fn is_locked(&self) -> bool {
        self.is_disabled || self.is_read_only
    }

    /// What a form asks of the code: all of it, or nothing when it is not required.
    fn checks(&self, code: &str) -> ControlChecks {
        let is_missing = code.is_empty() && self.is_required;
        let is_partial = !code.is_empty() && code.chars().count() < self.length;
        let message = match (is_missing, is_partial) {
            (true, _) => MISSING,
            (_, true) => INCOMPLETE,
            _ => "",
        };
        ControlChecks {
            validity: Validity {
                value_missing: is_missing,
                pattern_mismatch: is_partial,
                valid: Some(message.is_empty()),
                ..Validity::default()
            },
            message: message.to_string(),
            will_validate: !self.is_locked(),
        }
    }
}

#[derive(Clone, Copy)]
struct OtpScope {
    settings: CopyValue<Settings>,
    held: Held<String>,
    slots: CopyValue<Vec<FocusHandle>>,
    is_focused: Signal<bool>,
    focused_index: Signal<usize>,
    /// The slot to reach once the caller has accepted the code written beside it.
    next_focus: CopyValue<Option<(usize, String)>>,
    completed: CopyValue<Option<String>>,
    form: CopyValue<Option<Form>>,
    field: Option<FieldScope>,
    label: CopyValue<Option<SharedString>>,
}

impl OtpScope {
    fn settings(self) -> Settings {
        self.settings.peek().clone()
    }

    fn code(self) -> String {
        self.settings().normalized(&self.held.get())
    }

    fn code_now(self) -> String {
        self.settings().normalized(&self.held.peek())
    }

    fn active(self, code: &str) -> usize {
        let is_focused = self.is_focused.get();
        let focused_index = self.focused_index.get();
        let count = code.chars().count();
        active_index(is_focused, focused_index, count, self.settings().length)
    }

    fn field_state(self) -> FieldState {
        let around = self.field.map(FieldScope::state).unwrap_or_default();
        FieldState {
            disabled: self.settings().is_disabled,
            ..around
        }
    }

    fn focus_slot(self, index: usize) {
        let slots = self.slots.peek();
        let last = slots.len().saturating_sub(1);
        if let Some(slot) = slots.get(index.min(last)) {
            control::focus(slot);
        }
    }

    fn write(self, next: &str, focus: Option<usize>, reason: OtpReason) {
        let settings = self.settings();
        let next = settings.normalized(next);
        let current = self.code_now();
        let is_complete = completes(&next, &current, settings.length, reason);
        if next == current {
            if is_complete {
                self.complete(next);
            }
            return;
        }
        let next_focus = focus.map(|focus| (focus, next.clone()));
        self.next_focus.set(next_focus);
        let completed = is_complete.then(|| next.clone());
        self.completed.set(completed);
        self.held.change(next);
    }

    fn complete(self, code: String) {
        let settings = self.settings();
        if let Some(on_complete) = settings.on_complete {
            on_complete.call(code);
        }
        let form = self.form.peek().clone();
        if let Some(form) = form.filter(|_| settings.submits) {
            form.submit();
        }
    }

    fn follow(self, code: &str) {
        if let Some(field) = self.field {
            field.change(code);
        }
        let next_focus = self.next_focus.peek().clone();
        self.next_focus.set(None);
        let ready_focus = next_focus.filter(|(_, waited)| *waited == code);
        if let Some((index, _)) = ready_focus {
            self.focus_slot(index);
        }
        let completed = self.completed.peek().clone();
        self.completed.set(None);
        let ready_code = completed.filter(|waited| *waited == code);
        if let Some(waited) = ready_code {
            self.complete(waited);
        }
    }

    fn enter_slot(self, index: usize) {
        let count = self.code_now().chars().count();
        let target = focus_target(index, count, self.settings().length);
        match target {
            Some(target) => self.focus_slot(target),
            None => self.focused_index.set(index),
        }
    }

    fn write_at(self, index: usize, raw: String, reason: OtpReason) {
        let settings = self.settings();
        if settings.is_locked() {
            return;
        }
        let is_paste = reason == OtpReason::Pasted;
        let code = self.code_now();
        let (outcome, is_refused) =
            settings.with_rules(|rules| commit(&raw, is_paste, &code, index, rules));
        let refusal = settings.on_invalid.filter(|_| is_refused);
        if let Some(on_invalid) = refusal {
            on_invalid.call(raw);
        }
        match outcome {
            OtpCommit::Keep | OtpCommit::Restore => {}
            OtpCommit::Clear { code } => self.write(&code, None, OtpReason::Cleared),
            OtpCommit::Write { code, focus } => self.write(&code, Some(focus), reason),
        }
    }

    fn press_key(self, index: usize, event: &KeyDownEvent, window: &mut Window, cx: &mut App) {
        let settings = self.settings();
        let keystroke = &event.keystroke;
        let modifiers = keystroke.modifiers;
        let name = web_key(keystroke);
        let code = self.code_now();
        let holds_command = modifiers.control || modifiers.platform;
        let press = OtpKeyPress {
            key: &name,
            to_the_end: holds_command && !modifiers.alt,
            rtl: false,
            index,
            length: settings.length,
            code: &code,
            selects_all: true,
            read_only: settings.is_read_only,
        };
        let is_paste = holds_command && keystroke.key == "v";
        let action = if is_paste {
            OtpKey::Ignore
        } else {
            key_down(press)
        };
        let is_ignored = action == OtpKey::Ignore;
        match action {
            OtpKey::Ignore | OtpKey::Stop => {}
            OtpKey::Focus(target) => self.focus_slot(target),
            OtpKey::Edit { code, focus } => self.write(&code, Some(focus), OtpReason::Key),
        }
        let is_typed = name.chars().count() == 1 && !holds_command;
        let is_enter = name == "Enter";
        if is_ignored && is_paste {
            let pasted = cx.read_from_clipboard().and_then(|item| item.text());
            self.write_at(index, pasted.unwrap_or_default(), OtpReason::Pasted);
        } else if is_ignored && is_typed {
            self.write_at(index, name, OtpReason::Typed);
        } else if is_ignored && is_enter {
            self.submit(&code);
        } else if is_ignored {
            return;
        }
        window.prevent_default();
        cx.stop_propagation();
    }

    fn submit(self, code: &str) {
        if let Some(field) = self.field {
            field.enter(code);
        }
        let form = self.form.peek().clone();
        if let Some(form) = form {
            form.submit();
        }
    }
}

control! {
    OtpField as "otp-field" {
        props {
            length: usize = 0,
            validation_type: OtpValidation = OtpValidation::default(),
            mask: bool = false,
            disabled: bool = false,
            read_only: bool = false,
            required: bool = false,
            auto_submit: bool = false,
        }
        options { normalize_value: NormalizeValue }
        texts { value, default_value, input_mode, autocomplete, name, form }
        events {
            on_value_change(String),
            on_value_complete(String),
            on_value_invalid(String),
        }
    }
}

impl RenderOnce for OtpField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let field = try_use_context::<FieldScope>(window, cx);
        let form = try_use_context::<Form>(window, cx);
        let is_field_disabled = field.is_some_and(FieldScope::is_disabled);
        let is_disabled = self.disabled || is_field_disabled;
        let settings = Settings {
            length: self.length,
            validation: self.validation_type,
            normalize: self.normalize_value,
            is_disabled,
            is_read_only: self.read_only,
            is_required: self.required,
            is_masked: self.mask,
            submits: self.auto_submit,
            on_complete: self.on_value_complete,
            on_invalid: self.on_value_invalid,
        };
        let given = self.value.map(|value| value.to_string());
        let first = self.default_value.unwrap_or_default().to_string();
        let held = use_held(window, cx, given, || first, self.on_value_change);
        let scope = OtpScope {
            settings: use_hook(window, cx, || CopyValue::new(Settings::default())),
            held,
            slots: use_hook(window, cx, || CopyValue::new(Vec::new())),
            is_focused: use_signal(window, cx, || false),
            focused_index: use_signal(window, cx, || 0),
            next_focus: use_hook(window, cx, || CopyValue::new(None)),
            completed: use_hook(window, cx, || CopyValue::new(None)),
            form: use_hook(window, cx, || CopyValue::new(None)),
            field,
            label: use_hook(window, cx, || CopyValue::new(None)),
        };
        scope.settings.set(settings.clone());
        scope.form.set(form);
        let code = scope.code();
        if let Some(field) = field {
            let checked = settings;
            field.register(&code, move |code| checked.checks(code));
        }
        let previous = use_hook(window, cx, || CopyValue::new(None::<String>));
        use_reactive_effect(window, cx, code.clone(), move |code| {
            let before = previous.peek().clone();
            previous.set(Some(code.clone()));
            let has_changed = before.is_some_and(|before| before != code);
            if has_changed {
                scope.follow(&code);
            }
        });

        // The focus is inside the group as long as one of its slots has it.
        let around = use_focus_handle(window, cx);
        let on_focus = EventHandler::new(move |()| {
            scope.is_focused.set(true);
            if let Some(field) = field {
                field.focus();
            }
        });
        let on_blur = EventHandler::new(move |()| {
            scope.is_focused.set(false);
            if let Some(field) = field {
                field.blur(&scope.code_now());
            }
        });
        let events = FocusEvents {
            on_focus: Some(on_focus),
            on_blur: Some(on_blur),
            on_mounted: None,
        };
        use_focus_events(window, cx, &around, events);

        let take_focus: Act = Rc::new(move |_, _| {
            let count = scope.code_now().chars().count();
            scope.focus_slot(count);
        });
        let mut attributes = self.attributes;
        if let Some(id) = attributes.name() {
            let take_focus = take_focus.clone();
            use_labelled(window, cx, id, move |window, cx| take_focus(window, cx));
        }
        let label = name_from_label(window, cx, take_focus);
        attributes.set_default_label(label);
        attributes.set_default_role(Role::Group);
        scope.label.set(attributes.label());
        let count = code.chars().count();
        let element = attributes.draw(cn([otp_field(), self.look]));
        let element = mark_field(element, scope.field_state())
            .data("complete", count == self.length)
            .data("filled", count > 0)
            .data("focused", scope.is_focused.get())
            .data("readonly", self.read_only)
            .data("required", self.required)
            .track_focus(&around)
            .on_mouse_down(MouseButton::Left, |_, window, _| window.prevent_default())
            .children(self.children);
        provide(scope, element)
    }
}

control! {
    OtpFieldInput as "otp-field-input" {
        events { on_mounted(FocusHandle) }
    }
}

impl RenderOnce for OtpFieldInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scope = use_context::<OtpScope>(window, cx);
        let focus = use_focus_handle(window, cx);
        let slot = focus.clone();
        let index = use_hook(window, cx, move || {
            let mut slots = scope.slots.write();
            slots.push(slot);
            slots.len() - 1
        });
        let events = FocusEvents {
            on_focus: Some(EventHandler::new(move |()| scope.enter_slot(index))),
            on_blur: None,
            on_mounted: self.on_mounted,
        };
        use_focus_events(window, cx, &focus, events);

        let settings = scope.settings();
        let code = scope.code();
        let letter = slot_value(&code, index);
        let is_filled = !letter.is_empty();
        let is_focused = focus.is_focused(window);
        let is_enabled = !settings.is_disabled;
        let holds_tab_stop = scope.active(&code) == index;
        let mut attributes = self.attributes;
        attributes.set_default_role(Role::TextInput);
        let is_first = index == 0;
        let label = is_first.then(|| scope.label.get()).flatten();
        if let Some(label) = label {
            attributes.set_label(label);
        }
        let mut shown = letter;
        if is_filled && settings.is_masked {
            shown = HIDDEN_LETTER.to_string();
        }
        let selection = theme().primary.opacity(SELECTION_OPACITY);
        let text = div()
            .when(is_focused, |text| text.bg(selection))
            .child(shown.clone());
        let shows_caret = is_focused && !is_filled && !settings.is_read_only;
        let look = cn([control_recipe(), otp_field_input(), self.look]);
        let element = attributes.draw(look).aria_value(shown);
        let in_order = focus.clone().tab_index(0).tab_stop(holds_tab_stop);
        mark_field(element, scope.field_state())
            .data("complete", code.chars().count() == settings.length)
            .data("filled", is_filled)
            .data("focused", scope.is_focused.get())
            .data("readonly", settings.is_read_only)
            .data("required", settings.is_required)
            // A text field shows its focus after a press too.
            .data("focus-visible", is_focused)
            .when(is_enabled, |element| {
                element
                    .track_focus(&in_order)
                    .on_mouse_down(MouseButton::Left, move |_, window, _| {
                        window.prevent_default();
                        scope.focus_slot(index);
                    })
                    .on_key_down(move |event, window, cx| {
                        scope.press_key(index, event, window, cx);
                    })
            })
            .when(is_filled, |element| element.child(text))
            .when(shows_caret, |element| element.child(div().look(caret())))
    }
}

control! {
    OtpFieldSeparator as "otp-field-separator" {}
}

impl RenderOnce for OtpFieldSeparator {
    fn render(mut self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        self.attributes.set_default_role(Role::Splitter);
        self.attributes
            .draw(cn([otp_field_separator(), self.look]))
            .children(self.children)
    }
}

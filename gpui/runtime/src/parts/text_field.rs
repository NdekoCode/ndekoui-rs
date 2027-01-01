//! A line or a block of text that someone types in, without a look: `ui/input`, `ui/textarea` and
//! the raw `input { .. }` and `textarea { .. }` of the items are drawn over it. Typing, selection,
//! the clipboard and undo are the ones of `gpui_base::input`.

use std::cell::Cell;
use std::rc::Rc;

use gpui::prelude::*;
use gpui::{
    App, Context, Entity, FocusHandle, Focusable, KeyDownEvent, Role, SharedString, Subscription,
    Window,
};
use gpui_base::input::{
    InputAccessibility, InputBaseState, InputEditorStyle, InputEvent, InputMode, InputModeKind,
    TextareaMode,
};
use ndekoui_core::field::{ControlChecks, FieldState, Validity};

use crate::callback::EventHandler;
use crate::control::{
    Act, FocusEvents, Form, handle, name_from_label, use_focus_events, use_keys_before,
};
use crate::field_scope::FieldScope;
use crate::html::field_act;
use crate::labels::name_focus;
use crate::look::Look;
use crate::page;
use crate::state::try_use_context;
use crate::theme::theme;

const MISSING: &str = "Please fill out this field.";
const NOT_AN_EMAIL: &str = "Please enter an email address.";
const NOT_AN_ADDRESS: &str = "Please enter a URL.";
const SELECTION_OPACITY: f32 = 0.25;

/// What someone typed, as `oninput` hands it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FormEvent {
    value: String,
}

impl FormEvent {
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
        }
    }

    pub fn value(&self) -> String {
        self.value.clone()
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TextKind {
    #[default]
    Text,
    Password,
    Email,
    Url,
    Number,
}

impl TextKind {
    /// The `type` of an HTML input.
    pub fn named(name: &str) -> Self {
        match name {
            "password" => Self::Password,
            "email" => Self::Email,
            "url" => Self::Url,
            "number" => Self::Number,
            _ => Self::Text,
        }
    }

    fn accepts(self, value: &str) -> bool {
        let is_number = self == Self::Number;
        !is_number || value.chars().all(is_part_of_number)
    }
}

fn is_part_of_number(letter: char) -> bool {
    letter.is_ascii_digit() || matches!(letter, '-' | '+' | '.' | ',' | 'e' | 'E')
}

#[derive(Clone, Default)]
pub struct TextSettings {
    /// Given by a caller that keeps the value itself.
    pub value: Option<SharedString>,
    pub default_value: Option<SharedString>,
    pub placeholder: SharedString,
    /// The caller draws the placeholder itself, on as many lines as it takes.
    pub wraps_placeholder: bool,
    pub label: Option<SharedString>,
    pub name: Option<SharedString>,
    pub role: Option<Role>,
    pub kind: TextKind,
    pub is_disabled: bool,
    pub is_readonly: bool,
    pub is_required: bool,
    /// What is typed only searches: it is not the value of the field around it.
    pub is_outside_field: bool,
    pub max_length: Option<usize>,
    pub on_value_change: Option<EventHandler<String>>,
    pub on_input: Option<EventHandler<FormEvent>>,
    /// Called when the text changed and the field loses the focus, or on Enter.
    pub on_change: Option<EventHandler<FormEvent>>,
    pub on_focus: Option<EventHandler>,
    pub on_blur: Option<EventHandler>,
    pub on_key_down: Option<EventHandler<KeyDownEvent>>,
    pub on_mounted: Option<EventHandler<FocusHandle>>,
}

impl TextSettings {
    fn editor_placeholder(&self) -> SharedString {
        if self.wraps_placeholder {
            return SharedString::default();
        }
        self.placeholder.clone()
    }

    fn accepts(&self, value: &str) -> bool {
        let length = value.chars().count();
        let is_short_enough = self.max_length.is_none_or(|most| length <= most);
        is_short_enough && self.kind.accepts(value)
    }

    fn checks(&self, value: &str) -> ControlChecks {
        let will_validate = !self.is_disabled && !self.is_readonly;
        let message = self.message_for(value);
        let is_valid = message.is_empty();
        let is_missing = message == MISSING;
        ControlChecks {
            validity: Validity {
                value_missing: is_missing,
                type_mismatch: !is_valid && !is_missing,
                valid: Some(is_valid),
                ..Validity::default()
            },
            message: message.to_string(),
            will_validate,
        }
    }

    fn message_for(&self, value: &str) -> &'static str {
        let is_empty = value.is_empty();
        match self.kind {
            _ if is_empty && self.is_required => MISSING,
            _ if is_empty => "",
            TextKind::Email if !is_email(value) => NOT_AN_EMAIL,
            TextKind::Url if !is_address(value) => NOT_AN_ADDRESS,
            _ => "",
        }
    }
}

fn is_email(value: &str) -> bool {
    let Some((name, host)) = value.split_once('@') else {
        return false;
    };
    let has_space = value.contains(char::is_whitespace);
    let has_second_at = host.contains('@');
    let has_both_sides = !name.is_empty() && !host.is_empty();
    has_both_sides && !has_space && !has_second_at
}

fn is_address(value: &str) -> bool {
    let Some((scheme, rest)) = value.split_once(':') else {
        return false;
    };
    let is_scheme = scheme.chars().all(|letter| letter.is_ascii_alphanumeric());
    is_scheme && !scheme.is_empty() && !rest.is_empty()
}

pub trait TextMode: InputModeKind {
    const ROLE: Role;

    fn create(window: &mut Window, cx: &mut Context<InputBaseState<Self>>) -> InputBaseState<Self>;

    /// Only a single line can hide what is typed.
    fn mask(
        _state: &mut InputBaseState<Self>,
        _is_masked: bool,
        _window: &mut Window,
        _cx: &mut Context<InputBaseState<Self>>,
    ) {
    }
}

impl TextMode for InputMode {
    const ROLE: Role = Role::TextInput;

    fn create(window: &mut Window, cx: &mut Context<InputBaseState<Self>>) -> InputBaseState<Self> {
        InputBaseState::<Self>::new(window, cx)
    }

    fn mask(
        state: &mut InputBaseState<Self>,
        is_masked: bool,
        window: &mut Window,
        cx: &mut Context<InputBaseState<Self>>,
    ) {
        state.set_masked(is_masked, window, cx);
    }
}

impl TextMode for TextareaMode {
    const ROLE: Role = Role::MultilineTextInput;

    fn create(window: &mut Window, cx: &mut Context<InputBaseState<Self>>) -> InputBaseState<Self> {
        InputBaseState::<Self>::new(window, cx)
    }
}

thread_local! {
    static IS_TAB_LAST: Cell<bool> = const { Cell::new(false) };
}

/// The text, and the wire from what is typed to the handlers of the last draw.
struct Typing<M: TextMode> {
    state: Entity<InputBaseState<M>>,
    settings: TextSettings,
    field: Option<FieldScope>,
    form: Option<Form>,
    shown: SharedString,
    committed: SharedString,
    is_masked: bool,
    /// The whole window lost the focus: the text is found again as it was left.
    has_left_window: bool,
    _events: Subscription,
    _keys: Subscription,
}

impl<M: TextMode> Typing<M> {
    fn new(settings: TextSettings, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let given = settings.value.clone();
        let first = given.or_else(|| settings.default_value.clone());
        let first = first.unwrap_or_default();
        let placeholder = settings.editor_placeholder();
        let state = cx.new(|cx| {
            let state = M::create(window, cx).default_value(first.clone());
            state.placeholder(placeholder)
        });
        crate::input_mask::keep_text(&state.focus_handle(cx), &state);
        let events = cx.subscribe_in(&state, window, |typing, _, event, window, cx| match event {
            InputEvent::Change => typing.change(window, cx),
            InputEvent::PressEnter { .. } => typing.enter(window, cx),
            InputEvent::Focus => typing.focus(window, cx),
            InputEvent::Blur => typing.blur(window, cx),
        });
        let keys = cx.intercept_keystrokes(|event, _, _| {
            IS_TAB_LAST.set(event.keystroke.key == "tab");
        });
        Self {
            state,
            settings,
            field: None,
            form: None,
            shown: first.clone(),
            committed: first,
            is_masked: false,
            has_left_window: false,
            _events: events,
            _keys: keys,
        }
    }

    fn write(&mut self, value: SharedString, window: &mut Window, cx: &mut Context<Self>) {
        self.shown = value.clone();
        self.state.update(cx, |state, cx| {
            // The text after the caret stays: a space put in by a card number moves the caret too.
            let before = state.selected_range().end;
            let after = state.value().len().saturating_sub(before);
            let mut caret = value.len().saturating_sub(after);
            while !value.is_char_boundary(caret) {
                caret -= 1;
            }
            state.set_value(value, window, cx);
            state.set_selected_range(caret..caret, cx);
        });
    }

    fn change(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let typed = self.state.read(cx).value();
        let is_same = typed == self.shown;
        if is_same {
            return;
        }
        let is_refused = !self.settings.accepts(&typed);
        if is_refused {
            let before = self.shown.clone();
            self.write(before, window, cx);
            return;
        }
        self.shown = typed.clone();
        let event = FormEvent::new(typed.to_string());
        let on_input = self.settings.on_input.clone();
        let on_value_change = self.settings.on_value_change.clone();
        handle(window, cx, || {
            if let Some(on_input) = on_input {
                on_input.call(event.clone());
            }
            if let Some(on_value_change) = on_value_change {
                on_value_change.call(event.value());
            }
        });
        if let Some(field) = self.field {
            field.change(&typed);
        }
        cx.notify();
    }

    fn tell_change(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let has_changed = self.committed != self.shown;
        if !has_changed {
            return;
        }
        self.committed = self.shown.clone();
        let event = FormEvent::new(self.shown.to_string());
        if let Some(on_change) = self.settings.on_change.clone() {
            handle(window, cx, || on_change.call(event));
        }
    }

    fn enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if M::MULTI_LINE {
            return;
        }
        self.tell_change(window, cx);
        if let Some(field) = self.field {
            field.enter(&self.shown);
        }
        if let Some(form) = self.form.clone() {
            form.submit();
        }
    }

    fn focus(&self, window: &mut Window, cx: &mut Context<Self>) {
        // As in a browser, a line reached with Tab is chosen whole. One focused by code is not.
        let is_from_tab = window.last_input_was_keyboard() && IS_TAB_LAST.get();
        let is_found_again = self.has_left_window;
        if is_from_tab && !is_found_again && !M::MULTI_LINE {
            self.state
                .update(cx, |state, cx| state.select_all(window, cx));
        }
        let field = self.field.filter(|_| !self.settings.is_disabled);
        if let Some(field) = field {
            field.focus();
        }
    }

    fn blur(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.has_left_window = !window.is_window_active();
        self.tell_change(window, cx);
        if let Some(field) = self.field {
            field.blur(&self.shown);
        }
    }

    /// Follows the props of this draw.
    fn follow(&mut self, settings: TextSettings, window: &mut Window, cx: &mut Context<Self>) {
        let given = settings.value.clone();
        let is_composing = self.state.read(cx).is_composing();
        let changed = given.filter(|value| *value != self.shown && !is_composing);
        if let Some(value) = changed {
            self.committed = value.clone();
            self.write(value, window, cx);
            if let Some(field) = self.field {
                let shown = self.shown.clone();
                field.change(&shown);
            }
        }
        let is_masked = settings.kind == TextKind::Password;
        let role = settings.role.unwrap_or(M::ROLE);
        let accessibility = InputAccessibility::new(Some(role))
            .with_label(settings.label.clone())
            .with_placeholder(Some(settings.placeholder.clone()))
            .with_accessibility_id(settings.name.clone());
        let placeholder = settings.editor_placeholder();
        let is_disabled = settings.is_disabled;
        let is_readonly = settings.is_readonly;
        let changes_mask = self.is_masked != is_masked;
        self.is_masked = is_masked;
        let has_new_placeholder = self.settings.editor_placeholder() != placeholder;
        self.settings = settings;
        self.state.update(cx, |state, cx| {
            if has_new_placeholder {
                state.set_placeholder(placeholder, window, cx);
            }
            state.set_disabled(is_disabled, cx);
            state.set_readonly(is_readonly, cx);
            if changes_mask {
                M::mask(state, is_masked, window, cx);
            }
            state.set_accessibility(accessibility);
        });
    }
}

/// What a press on the label of a text does.
pub fn focus_act(focus: &FocusHandle) -> Act {
    let focus = focus.clone();
    Rc::new(move |window, cx| focus.focus(window, cx))
}

pub struct TextField<M: TextMode> {
    /// The text itself, to put inside the box that carries the look.
    pub state: Entity<InputBaseState<M>>,
    pub focus: FocusHandle,
    pub field: FieldState,
    pub value: SharedString,
}

impl<M: TextMode> TextField<M> {
    /// `page::focus_on`, `page::select_on` and the like find the field by these names.
    pub fn answer_to(&self, names: Vec<SharedString>) {
        for name in names {
            page::name_focus(name.clone(), &self.focus);
            page::name_field(name, field_act(&self.state));
        }
    }
}

#[track_caller]
pub fn use_text_field<M: TextMode>(
    window: &mut Window,
    cx: &mut App,
    mut settings: TextSettings,
) -> TextField<M> {
    let field = try_use_context::<FieldScope>(window, cx);
    let field = field.filter(|_| !settings.is_outside_field);
    let form = try_use_context::<Form>(window, cx);
    settings.is_disabled |= field.is_some_and(FieldScope::is_disabled);
    let is_disabled = settings.is_disabled;
    let events = FocusEvents {
        on_focus: settings.on_focus.clone(),
        on_blur: settings.on_blur.clone(),
        on_mounted: settings.on_mounted.clone(),
    };
    let on_key_down = settings.on_key_down.clone();
    let name = settings.name.clone();
    let checked = settings.clone();
    let first = settings.clone();
    let typing =
        window.use_keyed_state("text", cx, |window, cx| Typing::<M>::new(first, window, cx));
    let state = typing.read(cx).state.clone();
    let focus = state.focus_handle(cx);
    let label = name_from_label(window, cx, focus_act(&focus));
    settings.label = settings.label.or(label);
    let value = typing.update(cx, |typing, cx| {
        typing.field = field;
        typing.form = form;
        typing.follow(settings, window, cx);
        typing.shown.clone()
    });
    if let Some(field) = field {
        field.register(&value, move |value| checked.checks(value));
    }
    if let Some(name) = name {
        name_focus(window, cx, name, &focus);
    }
    use_focus_events(window, cx, &focus, events);
    use_keys_before(window, cx, &focus, on_key_down);
    let around = field.map(FieldScope::state).unwrap_or_default();
    TextField {
        state,
        focus,
        field: FieldState {
            disabled: is_disabled,
            ..around
        },
        value,
    }
}

/// The colours of the text, of the caret and of the selection, from the look of the box around.
pub fn paint_text<M: TextMode>(state: &Entity<InputBaseState<M>>, look: &Look, cx: &mut App) {
    let theme = theme();
    let ink = look.clone().text_style().color;
    let foreground = ink.unwrap_or(theme.foreground);
    let placeholder = look
        .placeholder_look()
        .and_then(|look| look.clone().text_style().color);
    let style = InputEditorStyle {
        foreground,
        muted_foreground: placeholder.unwrap_or(theme.muted_foreground),
        caret: foreground,
        // The editor cannot recolour the selected letters: the fill stays light under them.
        selection: theme.primary.opacity(SELECTION_OPACITY),
        ..InputEditorStyle::default()
    };
    let align = look.clone().style().text.text_align;
    state.update(cx, |state, cx| {
        state.set_editor_style(style);
        state.set_text_align(align.unwrap_or_default(), cx);
    });
}

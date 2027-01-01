#![allow(dead_code, reason = "a project uses only some of the parts")]

use gpui::{
    ClickEvent, Context, CursorStyle, Entity, FocusHandle, Focusable, Pixels, Role, Subscription,
};
use gpui_base::input::{InputAccessibility, InputEvent, Textarea, TextareaState};
use ndekoui_gpui::icons::SendIcon;
use ndekoui_gpui::prelude::*;
use ndekoui_gpui::theme::theme;
use ndekoui_gpui::tooltip::OpenChangeReason;

use crate::components::lib::recipes::control_recipe;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::tooltip::{
    Side, Tooltip, TooltipContent, TooltipProvider, TooltipTrigger,
};

const DEFAULT_MAX_HEIGHT: f64 = 240.0;

const LINE_HEIGHT: Pixels = px(20.0);

const FIELD_PADDING: f64 = 12.0;

const UNLIMITED_ROWS: usize = 10_000;

const FOCUS_REACH: Pixels = px(3.0);

fn root() -> Look {
    let edge = theme().foreground.opacity(0.3);
    let night_edge = theme().foreground.opacity(0.25);
    let halo = theme().ring.opacity(0.25);
    Look::new()
        .rounded(theme().radius_xl)
        .p_2()
        .focus_within(move |look| look.border_color(edge).ring(FOCUS_REACH, halo))
        .dark(move |look| look.focus_within(move |look| look.border_color(night_edge)))
}

fn textarea() -> Look {
    Look::new()
        .w_full()
        .min_h_10()
        .px_2()
        .py(px(6.0))
        .line_height(LINE_HEIGHT)
}

fn actions() -> Look {
    Look::new().flex().items_center().gap_1()
}

#[derive(Clone, Debug, PartialEq)]
pub enum MaxHeight {
    Pixels(f64),
}

impl Default for MaxHeight {
    fn default() -> Self {
        Self::Pixels(DEFAULT_MAX_HEIGHT)
    }
}

impl MaxHeight {
    fn rows(&self) -> usize {
        let Self::Pixels(height) = self;
        let text_height = height - FIELD_PADDING;
        let rows = text_height / f64::from(LINE_HEIGHT);
        let whole_rows = rows.floor().max(1.0);
        whole_rows as usize
    }
}

#[derive(Clone, PartialEq)]
struct PromptSettings {
    is_loading: bool,
    disabled: bool,
    max_height: MaxHeight,
    given_value: Option<String>,
}

type Slot<A> = CopyValue<Option<Callback<A>>>;

#[derive(Clone, Copy)]
pub struct PromptInputContext {
    settings: CopyValue<PromptSettings>,
    internal_value: Signal<String>,
    on_value_change: Slot<String>,
    on_submit: Slot<()>,
    field: CopyValue<Option<Entity<TextareaState>>>,
}

impl PromptInputContext {
    pub fn is_loading(&self) -> bool {
        self.settings.peek().is_loading
    }

    pub fn disabled(&self) -> bool {
        self.settings.peek().disabled
    }

    pub fn max_height(&self) -> MaxHeight {
        self.settings.peek().max_height.clone()
    }

    pub fn value(&self) -> String {
        let given = self.settings.peek().given_value.clone();
        given.unwrap_or_else(|| self.internal_value.get())
    }

    pub fn set_value(&self, next_value: String) {
        let is_controlled = self.settings.peek().given_value.is_some();
        if !is_controlled {
            self.internal_value.set(next_value.clone());
        }
        let on_value_change = self.on_value_change.get();
        if let Some(on_value_change) = on_value_change {
            on_value_change.call(next_value);
        }
    }

    pub fn submit(&self) {
        let on_submit = self.on_submit.get();
        if let Some(on_submit) = on_submit {
            on_submit.call(());
        }
    }

    fn focus_field(&self, window: &mut Window, cx: &mut App) {
        let is_disabled = self.disabled();
        let field = self.field.get();
        let Some(field) = field else {
            return;
        };
        if is_disabled {
            return;
        }
        field.update(cx, |state, cx| state.focus(window, cx));
    }
}

#[track_caller]
pub fn use_prompt_input(window: &mut Window, cx: &mut App) -> PromptInputContext {
    try_use_context::<PromptInputContext>(window, cx)
        .expect("use_prompt_input must be used within a PromptInput")
}

pub struct PromptInput {
    key: Key,
    is_loading: bool,
    value: Option<SharedString>,
    on_value_change: Option<Callback<String>>,
    max_height: MaxHeight,
    on_submit: Option<Callback<()>>,
    disabled: bool,
    look: Look,
    children: Vec<AnyElement>,
}

component!(PromptInput);
ndekoui_gpui::default_new!(PromptInput);

impl PromptInput {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            is_loading: false,
            value: None,
            on_value_change: None,
            max_height: MaxHeight::default(),
            on_submit: None,
            disabled: false,
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn is_loading(mut self, is_loading: bool) -> Self {
        self.is_loading = is_loading;
        self
    }

    pub fn value(mut self, value: impl Into<SharedString>) -> Self {
        self.value = Some(value.into());
        self
    }

    pub fn on_value_change(mut self, on_value_change: impl Fn(String) + 'static) -> Self {
        self.on_value_change = Some(Callback::new(on_value_change));
        self
    }

    pub fn max_height(mut self, max_height: MaxHeight) -> Self {
        self.max_height = max_height;
        self
    }

    pub fn on_submit(mut self, on_submit: impl Fn(()) + 'static) -> Self {
        self.on_submit = Some(Callback::new(on_submit));
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for PromptInput {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PromptInput {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let is_disabled = self.disabled;
        let given_value = self.value.map(String::from);
        let settings = PromptSettings {
            is_loading: self.is_loading,
            disabled: is_disabled,
            max_height: self.max_height,
            given_value: given_value.clone(),
        };
        let first_settings = settings.clone();
        let context = PromptInputContext {
            settings: use_hook(window, cx, || CopyValue::new(first_settings)),
            internal_value: use_signal(window, cx, || given_value.unwrap_or_default()),
            on_value_change: use_hook(window, cx, || CopyValue::new(None)),
            on_submit: use_hook(window, cx, || CopyValue::new(None)),
            field: use_hook(window, cx, || CopyValue::new(None)),
        };
        context.settings.set(settings);
        context.on_value_change.set(self.on_value_change);
        context.on_submit.set(self.on_submit);
        let mut state_look = Look::new().cursor(CursorStyle::IBeam);
        if is_disabled {
            state_look = Look::new()
                .cursor(CursorStyle::OperationNotAllowed)
                .opacity(0.6);
        }
        let field = div()
            .id("prompt-input")
            .look(cn([control_recipe(), root(), state_look, self.look]))
            .on_mouse_down(MouseButton::Left, move |_, window, cx| {
                let has_taken_focus = window.default_prevented();
                if has_taken_focus {
                    return;
                }
                window.prevent_default();
                context.focus_field(window, cx);
            })
            .children(self.children);
        provide(context, TooltipProvider::new().child(field))
    }
}

/// The text being written, and the wire from what is typed to the prompt.
struct PromptField {
    state: Entity<TextareaState>,
    placeholder: SharedString,
    rows: Option<usize>,
    _typing: Subscription,
}

impl PromptField {
    fn new(prompt: PromptInputContext, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let first_value = prompt.value();
        let state = cx.new(|cx| {
            TextareaState::new(window, cx)
                .submit_on_enter(true)
                .default_value(first_value)
        });
        let typing = cx.subscribe(
            &state,
            move |_, state, event: &InputEvent, cx| match event {
                InputEvent::Change => {
                    let next_value = state.read(cx).value().to_string();
                    let is_same = next_value == prompt.value();
                    if !is_same {
                        prompt.set_value(next_value);
                    }
                }
                InputEvent::PressEnter { shift: false, .. } => prompt.submit(),
                _ => {}
            },
        );
        Self {
            state,
            placeholder: SharedString::default(),
            rows: None,
            _typing: typing,
        }
    }

    fn show_value(&self, value: &str, window: &mut Window, cx: &mut Context<Self>) {
        let state = self.state.read(cx);
        let shown = state.value();
        let is_same = shown == value;
        let is_composing = state.is_composing();
        if is_same || is_composing {
            return;
        }
        let value = value.to_string();
        self.state.update(cx, |state, cx| {
            state.set_value("", window, cx);
            state.insert(value, window, cx);
        });
    }

    fn show_placeholder(
        &mut self,
        placeholder: SharedString,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let is_same = self.placeholder == placeholder;
        if is_same {
            return;
        }
        self.placeholder = placeholder.clone();
        self.state.update(cx, |state, cx| {
            state.set_placeholder(placeholder, window, cx);
        });
    }

    fn grow_to(&mut self, rows: usize, cx: &mut Context<Self>) {
        let is_same = self.rows == Some(rows);
        if is_same {
            return;
        }
        self.rows = Some(rows);
        self.state
            .update(cx, |state, cx| state.set_auto_grow(1, rows, cx));
    }
}

pub struct PromptInputTextarea {
    key: Key,
    disable_autosize: bool,
    id: Option<SharedString>,
    aria_label: Option<SharedString>,
    placeholder: SharedString,
    readonly: bool,
    look: Look,
    on_mounted: Option<Callback<FocusHandle>>,
}

component!(PromptInputTextarea);
ndekoui_gpui::default_new!(PromptInputTextarea);

impl PromptInputTextarea {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            disable_autosize: false,
            id: None,
            aria_label: None,
            placeholder: SharedString::default(),
            readonly: false,
            look: Look::new(),
            on_mounted: None,
        }
    }

    pub fn disable_autosize(mut self, disable_autosize: bool) -> Self {
        self.disable_autosize = disable_autosize;
        self
    }

    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }

    pub fn placeholder(mut self, placeholder: impl Into<SharedString>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    pub fn readonly(mut self, readonly: bool) -> Self {
        self.readonly = readonly;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn on_mounted(mut self, on_mounted: impl Fn(FocusHandle) + 'static) -> Self {
        self.on_mounted = Some(Callback::new(on_mounted));
        self
    }
}

fn rows_of(disable_autosize: bool, max_height: &MaxHeight) -> usize {
    if disable_autosize {
        return UNLIMITED_ROWS;
    }
    max_height.rows()
}

impl RenderOnce for PromptInputTextarea {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let prompt = use_prompt_input(window, cx);
        let field = window.use_keyed_state("field", cx, |window, cx| {
            PromptField::new(prompt, window, cx)
        });
        let value = prompt.value();
        let rows = rows_of(self.disable_autosize, &prompt.max_height());
        let is_disabled = prompt.disabled();
        let is_readonly = self.readonly;
        let placeholder = self.placeholder;
        let accessibility = InputAccessibility::new(Some(Role::MultilineTextInput))
            .with_label(self.aria_label)
            .with_placeholder(Some(placeholder.clone()))
            .with_accessibility_id(self.id);
        let state = field.update(cx, |field, cx| {
            field.show_value(&value, window, cx);
            field.show_placeholder(placeholder, window, cx);
            field.grow_to(rows, cx);
            field.state.clone()
        });
        state.update(cx, |state, cx| {
            state.set_disabled(is_disabled, cx);
            state.set_readonly(is_readonly, cx);
            state.set_accessibility(accessibility);
        });
        prompt.field.set(Some(state.clone()));
        let focus = state.focus_handle(cx);
        let on_mounted = self.on_mounted;
        use_hook(window, cx, || {
            if let Some(on_mounted) = &on_mounted {
                on_mounted.call(focus);
            }
        });
        div()
            .look(cn([textarea(), self.look]))
            .child(Textarea::new(&state))
    }
}

pub struct PromptInputActions {
    key: Key,
    look: Look,
    children: Vec<AnyElement>,
}

component!(PromptInputActions);
ndekoui_gpui::default_new!(PromptInputActions);

impl PromptInputActions {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            look: Look::new(),
            children: Vec::new(),
        }
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl ParentElement for PromptInputActions {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PromptInputActions {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .look(cn([actions(), self.look]))
            .children(self.children)
    }
}

pub struct PromptInputAction {
    key: Key,
    tooltip: SharedString,
    side: Side,
    look: Look,
    trigger_look: Look,
    aria_label: Option<SharedString>,
    on_click: Option<Callback<ClickEvent>>,
    open: Option<bool>,
    default_open: bool,
    on_open_change: Option<Callback<(bool, OpenChangeReason)>>,
    children: Vec<AnyElement>,
}

component!(PromptInputAction);
ndekoui_gpui::default_new!(PromptInputAction);

impl PromptInputAction {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            tooltip: SharedString::default(),
            side: Side::Top,
            look: Look::new(),
            trigger_look: Look::new(),
            aria_label: None,
            on_click: None,
            open: None,
            default_open: false,
            on_open_change: None,
            children: Vec::new(),
        }
    }

    pub fn tooltip(mut self, tooltip: impl Into<SharedString>) -> Self {
        self.tooltip = tooltip.into();
        self
    }

    pub fn side(mut self, side: Side) -> Self {
        self.side = side;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    pub fn trigger_look(mut self, trigger_look: Look) -> Self {
        self.trigger_look = trigger_look;
        self
    }

    pub fn aria_label(mut self, aria_label: impl Into<SharedString>) -> Self {
        self.aria_label = Some(aria_label.into());
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(ClickEvent) + 'static) -> Self {
        self.on_click = Some(Callback::new(on_click));
        self
    }

    pub fn open(mut self, open: impl Into<Option<bool>>) -> Self {
        self.open = open.into();
        self
    }

    pub fn default_open(mut self, default_open: bool) -> Self {
        self.default_open = default_open;
        self
    }

    pub fn on_open_change(
        mut self,
        on_open_change: impl Fn((bool, OpenChangeReason)) + 'static,
    ) -> Self {
        self.on_open_change = Some(Callback::new(on_open_change));
        self
    }
}

impl ParentElement for PromptInputAction {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for PromptInputAction {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let prompt = use_prompt_input(window, cx);
        let mut trigger = TooltipTrigger::new()
            .disabled(prompt.disabled())
            .look(self.trigger_look)
            .children(self.children);
        if let Some(label) = self.aria_label {
            trigger = trigger.aria_label(label);
        }
        if let Some(on_click) = self.on_click {
            trigger = trigger.on_click(move |event| on_click.call(event));
        }
        let content = TooltipContent::new()
            .side(self.side)
            .look(self.look)
            .child(self.tooltip);
        let mut tooltip = Tooltip::new().default_open(self.default_open);
        if let Some(open) = self.open {
            tooltip = tooltip.open(open);
        }
        if let Some(on_open_change) = self.on_open_change {
            tooltip = tooltip.on_open_change(move |change| on_open_change.call(change));
        }
        tooltip.child(trigger).child(content)
    }
}

fn stop_glyph() -> gpui::Div {
    div()
        .size(px(10.0))
        .rounded(px(2.0))
        .bg(theme().primary_foreground)
}

fn glyph_of(is_loading: bool) -> AnyElement {
    if is_loading {
        return stop_glyph().into_any_element();
    }
    SendIcon::new().into_any_element()
}

fn submit_label_of(is_loading: bool, send: SharedString, stop: SharedString) -> SharedString {
    if is_loading {
        return stop;
    }
    send
}

fn submit_mode_of(is_loading: bool) -> &'static str {
    if is_loading {
        return "stop";
    }
    "send"
}

pub struct PromptInputSubmit {
    key: Key,
    on_stop: Option<Callback<()>>,
    can_submit: Option<bool>,
    send_label: SharedString,
    stop_label: SharedString,
    disabled: bool,
    variant: ButtonVariant,
    size: ButtonSize,
    look: Look,
}

component!(PromptInputSubmit);
ndekoui_gpui::default_new!(PromptInputSubmit);

impl PromptInputSubmit {
    #[track_caller]
    pub fn new() -> Self {
        Self {
            key: Key::here(),
            on_stop: None,
            can_submit: None,
            send_label: SharedString::from("Send"),
            stop_label: SharedString::from("Stop"),
            disabled: false,
            variant: ButtonVariant::Default,
            size: ButtonSize::Icon,
            look: Look::new(),
        }
    }

    pub fn on_stop(mut self, on_stop: impl Fn(()) + 'static) -> Self {
        self.on_stop = Some(Callback::new(on_stop));
        self
    }

    pub fn can_submit(mut self, can_submit: impl Into<Option<bool>>) -> Self {
        self.can_submit = can_submit.into();
        self
    }

    pub fn send_label(mut self, send_label: impl Into<SharedString>) -> Self {
        self.send_label = send_label.into();
        self
    }

    pub fn stop_label(mut self, stop_label: impl Into<SharedString>) -> Self {
        self.stop_label = stop_label.into();
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    pub fn look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }
}

impl RenderOnce for PromptInputSubmit {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let prompt = use_prompt_input(window, cx);
        let is_loading = prompt.is_loading();
        let value = prompt.value();
        let has_text = !value.trim().is_empty();
        let has_content = self.can_submit.unwrap_or(has_text);
        let on_stop = self.on_stop;
        let has_stop = on_stop.is_some();
        let is_stoppable = is_loading && has_stop;
        let is_sendable = !is_loading && has_content;
        let is_actionable = is_stoppable || is_sendable;
        let is_blocked = self.disabled || prompt.disabled();
        let is_disabled = is_blocked || !is_actionable;
        let label = submit_label_of(is_loading, self.send_label, self.stop_label);
        let glyph = Swap::new()
            .swap_key(submit_mode_of(is_loading))
            .content(move || glyph_of(is_loading));
        Button::new()
            .variant(self.variant)
            .size(self.size)
            .aria_label(label)
            .disabled(is_disabled)
            .look(self.look)
            .on_click(move |_| {
                if !is_loading {
                    prompt.submit();
                    return;
                }
                if let Some(on_stop) = &on_stop {
                    on_stop.call(());
                }
            })
            .child(glyph)
    }
}

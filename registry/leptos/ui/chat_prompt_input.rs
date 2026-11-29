#![allow(dead_code, reason = "a project uses only some of the parts")]

use leptos::context::Provider;
use leptos::ev;
use leptos::html;
use leptos::prelude::*;
use leptos::wasm_bindgen::JsCast;
use leptos::web_sys::{Element, HtmlElement, HtmlTextAreaElement};
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::SendIcon;
use ndekoui_leptos::tooltip::OpenChangeReason;

use crate::components::lib::recipes::CONTROL_RECIPE;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::textarea::Textarea;
use crate::components::ui::tooltip::{
    Side, Tooltip, TooltipContent, TooltipProvider, TooltipTrigger,
};

const ROOT: &str = "cursor-text rounded-xl p-2";

const ROOT_FOCUS: &str = "focus-within:border-foreground/30 focus-within:ring-ring/25 dark:focus-within:border-foreground/25 focus-within:ring-[3px]";

const ROOT_DISABLED: &str = "data-disabled:cursor-not-allowed data-disabled:opacity-60";

const TEXTAREA: &str = "max-h-none min-h-10 border-0 bg-transparent px-2 py-1.5 shadow-none ring-0 focus-visible:ring-0 dark:bg-transparent";

const ACTIONS: &str = "flex items-center gap-1";

/// A click on one of these keeps its own focus instead of moving it to the field.
const INTERACTIVE_TARGET: &str =
    r#"button, a, input, select, textarea, [role="button"], [role="option"]"#;

const DEFAULT_MAX_HEIGHT: f64 = 240.0;

/// How tall the field grows before it scrolls.
#[derive(Clone, Debug, PartialEq)]
pub enum MaxHeight {
    /// A height in pixels.
    Pixels(f64),
    /// Any CSS length, such as `50vh`.
    Css(String),
}

impl Default for MaxHeight {
    fn default() -> Self {
        Self::Pixels(DEFAULT_MAX_HEIGHT)
    }
}

/// The inline height that fits `scroll_height` without passing `max_height`.
fn max_height_css_of(max_height: &MaxHeight, scroll_height: i32) -> String {
    match max_height {
        MaxHeight::Pixels(limit) => {
            let content = f64::from(scroll_height);
            let height = content.min(*limit);
            format!("{height}px")
        }
        MaxHeight::Css(limit) => format!("min({scroll_height}px, {limit})"),
    }
}

/// What the parts of a prompt input share, as `usePromptInput` gives it.
#[derive(Clone, Copy)]
pub struct PromptInputContext {
    /// Whether an answer is on its way: Send becomes Stop.
    pub is_loading: Signal<bool>,
    /// The text of the field.
    pub value: Signal<String>,
    /// How tall the field grows.
    pub max_height: Signal<MaxHeight>,
    /// Whether the whole input takes no input.
    pub disabled: Signal<bool>,
    set_value: Callback<String>,
    on_submit: Option<Callback<()>>,
    textarea: NodeRef<html::Textarea>,
}

impl PromptInputContext {
    /// Changes the text of the field.
    pub fn set_value(&self, next_value: String) {
        self.set_value.run(next_value);
    }

    /// Sends the prompt, as Enter does.
    pub fn submit(&self) {
        let Some(on_submit) = self.on_submit else {
            return;
        };
        on_submit.run(());
    }
}

/// The prompt input the calling part is drawn in, as `usePromptInput`.
pub fn use_prompt_input() -> PromptInputContext {
    use_context::<PromptInputContext>().expect("use_prompt_input must be used within a PromptInput")
}

fn is_interactive_target(event: &ev::MouseEvent) -> bool {
    let target = event.target();
    let element = target.and_then(|target| target.dyn_into::<Element>().ok());
    let Some(element) = element else {
        return false;
    };
    let closest = element.closest(INTERACTIVE_TARGET);
    matches!(closest, Ok(Some(_)))
}

/// `data-*` set to `true` while `is_on`, as React prints `data-x={true}`.
fn flag_of(is_on: bool) -> Option<&'static str> {
    is_on.then_some("true")
}

/// A composer: a field that grows with its text, and a row of actions.
/// A click anywhere on it that is not on a control focuses the field.
/// Without `value` it keeps its own text.
#[component]
pub fn PromptInput(
    #[prop(into, optional)] is_loading: Signal<bool>,
    /// The text, for a caller that keeps it; changes come through `on_value_change`.
    #[prop(into, optional)]
    value: MaybeProp<String>,
    #[prop(into, optional)] on_value_change: Option<Callback<String>>,
    #[prop(into, optional)] max_height: Signal<MaxHeight>,
    /// Runs on Enter and on Send.
    #[prop(into, optional)]
    on_submit: Option<Callback<()>>,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, optional)] class: MaybeProp<String>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
    children: Children,
) -> impl IntoView {
    let initial_value = value.get_untracked();
    let internal_value = RwSignal::new(initial_value.unwrap_or_default());
    let textarea = NodeRef::<html::Textarea>::new();
    let current_value = Signal::derive(move || {
        let given = value.get();
        given.unwrap_or_else(|| internal_value.get())
    });
    let set_value = Callback::new(move |next_value: String| {
        let is_controlled = value.with_untracked(Option::is_some);
        if !is_controlled {
            internal_value.set(next_value.clone());
        }
        if let Some(on_value_change) = on_value_change {
            on_value_change.run(next_value);
        }
    });
    let context = PromptInputContext {
        is_loading,
        value: current_value,
        max_height,
        disabled,
        set_value,
        on_submit,
        textarea,
    };
    let focus_textarea = move |event: ev::MouseEvent| {
        if let Some(on_click) = on_click {
            on_click.run(event.clone());
        }
        if disabled.get_untracked() {
            return;
        }
        if is_interactive_target(&event) {
            return;
        }
        let Some(field) = textarea.get_untracked() else {
            return;
        };
        let _ = field.focus();
    };
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[
            CONTROL_RECIPE,
            ROOT,
            ROOT_FOCUS,
            ROOT_DISABLED,
            &caller_classes,
        ])
    };
    let data_disabled = move || flag_of(disabled.get());
    let data_loading = move || flag_of(is_loading.get());

    view! {
        <TooltipProvider>
            <div
                data-slot="prompt-input"
                data-disabled=data_disabled
                data-loading=data_loading
                on:click=focus_textarea
                class=classes
            >
                <Provider value=context>{children()}</Provider>
            </div>
        </TooltipProvider>
    }
}

/// Sets the field's inline height to fit its text, up to `max_height`.
fn fit_height(field: &HtmlTextAreaElement, max_height: &MaxHeight) {
    let style = HtmlElement::style(field);
    let _ = style.set_property("height", "auto");
    let scroll_height = field.scroll_height();
    let height = max_height_css_of(max_height, scroll_height);
    let _ = style.set_property("height", &height);
}

/// The field of a prompt input. Enter sends the prompt, Shift+Enter starts
/// a new line, and the field grows with its text unless
/// `disable_autosize`. Its other attributes reach the `<textarea>`
/// through `attr:`.
#[component]
pub fn PromptInputTextarea(
    #[prop(optional)] disable_autosize: bool,
    #[prop(into, optional)] class: MaybeProp<String>,
    /// Runs first; a handler that prevents the default keeps Enter from sending.
    #[prop(into, optional)]
    on_key_down: Option<Callback<ev::KeyboardEvent>>,
) -> impl IntoView {
    let context = use_prompt_input();
    let textarea = context.textarea;
    Effect::new(move |_| {
        let _ = context.value.get();
        let max_height = context.max_height.get();
        let Some(field) = textarea.get() else {
            return;
        };
        if disable_autosize {
            return;
        }
        fit_height(&field, &max_height);
    });
    let change = move |event: ev::Event| {
        let next_value = event_target_value(&event);
        context.set_value(next_value);
    };
    let key_down = move |event: ev::KeyboardEvent| {
        if let Some(on_key_down) = on_key_down {
            on_key_down.run(event.clone());
        }
        if event.default_prevented() {
            return;
        }
        let is_enter = event.key() == "Enter";
        let is_new_line = event.shift_key();
        let is_composing = event.is_composing();
        let is_plain_enter = is_enter && !is_new_line;
        let should_submit = is_plain_enter && !is_composing;
        if !should_submit {
            return;
        }
        event.prevent_default();
        context.submit();
    };
    let classes = Signal::derive(move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[TEXTAREA, &caller_classes])
    });
    let current_value = move || context.value.get();
    let is_disabled = move || context.disabled.get();
    // The server writes the starting text inside the `<textarea>`, as React does.
    let starting_value = context.value.get_untracked();
    let has_starting_text = !starting_value.is_empty();
    let starting_text = has_starting_text.then_some(starting_value);

    view! {
        <Textarea
            class=classes
            nostrip:default_value=starting_text
            attr:rows="1"
            attr:disabled=is_disabled
            prop:value=current_value
            on:input=change
            on:keydown={key_down}
            {..}
            node_ref=textarea
        />
    }
}

/// The row of actions under the field.
#[component]
pub fn PromptInputActions(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || {
        let caller_class = class.get();
        let caller_classes = caller_class.unwrap_or_default();
        cn(&[ACTIONS, &caller_classes])
    };

    view! {
        <div data-slot="prompt-input-actions" class=classes>
            {children()}
        </div>
    }
}

/// An action with a tooltip. Its children are drawn in the trigger's
/// button, as React's `render={children}` draws its `Button`:
/// `trigger_class` gives it a button's look, `label` its accessible name
/// and `on_click` its action. A disabled prompt input turns its tooltip off.
#[component]
pub fn PromptInputAction(
    /// What the tooltip says.
    #[prop(into)]
    tooltip: String,
    #[prop(optional, default = Side::Top)] side: Side,
    /// The tooltip's classes.
    #[prop(into, optional)]
    class: MaybeProp<String>,
    /// The classes of the action's button, such as a button's look.
    #[prop(into, optional)]
    trigger_class: MaybeProp<String>,
    /// The button's accessible name, its `aria-label`.
    #[prop(into, optional)]
    label: MaybeProp<String>,
    #[prop(into, optional)] on_click: Option<Callback<ev::MouseEvent>>,
    #[prop(optional, into)] open: MaybeProp<bool>,
    #[prop(optional)] default_open: bool,
    #[prop(optional, into)] on_open_change: Option<Callback<(bool, OpenChangeReason)>>,
    children: Children,
) -> impl IntoView {
    let context = use_prompt_input();
    let is_disabled = Signal::derive(move || context.disabled.get());

    view! {
        <Tooltip open=open default_open=default_open nostrip:on_open_change=on_open_change>
            <TooltipTrigger
                class=trigger_class
                disabled=is_disabled
                nostrip:on_click=on_click
                attr:aria-label=move || label.get()
            >
                {children()}
            </TooltipTrigger>
            <TooltipContent side=side class=class>
                {tooltip.clone()}
            </TooltipContent>
        </Tooltip>
    }
}

/// The square drawn while an answer streams in.
#[component]
fn StopGlyph() -> impl IntoView {
    view! { <span aria-hidden="true" class="size-2.5 rounded-[2px] bg-current" /> }
}

fn submit_label_of(is_loading: bool, send_label: &str, stop_label: &str) -> String {
    if is_loading {
        return stop_label.to_string();
    }
    send_label.to_string()
}

fn submit_mode_of(is_loading: bool) -> &'static str {
    if is_loading {
        return "stop";
    }
    "send"
}

/// Sends the prompt, or stops the answer while it loads. It waits
/// disabled while the field is empty, and while loading without
/// `on_stop`.
#[component]
pub fn PromptInputSubmit(
    /// Shown as Stop while loading; without it the button waits disabled.
    #[prop(into, optional)]
    on_stop: Option<Callback<()>>,
    /// Overrides the text check, for a prompt that can be sent with attachments only.
    #[prop(into, optional)]
    can_submit: MaybeProp<bool>,
    #[prop(into, default = "Send".to_string())] send_label: String,
    #[prop(into, default = "Stop".to_string())] stop_label: String,
    #[prop(into, optional)] disabled: Signal<bool>,
    #[prop(into, default = Signal::stored(ButtonVariant::Default))] variant: Signal<ButtonVariant>,
    #[prop(into, default = Signal::stored(ButtonSize::Icon))] size: Signal<ButtonSize>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let context = use_prompt_input();
    let has_stop = on_stop.is_some();
    let is_disabled = Signal::derive(move || {
        let is_loading = context.is_loading.get();
        let has_text = context.value.with(|value| !value.trim().is_empty());
        let given = can_submit.get();
        let has_content = given.unwrap_or(has_text);
        let is_stoppable = is_loading && has_stop;
        let is_sendable = !is_loading && has_content;
        let is_actionable = is_stoppable || is_sendable;
        let is_turned_off = disabled.get();
        let is_input_disabled = context.disabled.get();
        let is_blocked = is_turned_off || is_input_disabled;
        is_blocked || !is_actionable
    });
    let label = move || {
        let is_loading = context.is_loading.get();
        submit_label_of(is_loading, &send_label, &stop_label)
    };
    let mode = Signal::derive(move || {
        let is_loading = context.is_loading.get();
        submit_mode_of(is_loading).to_string()
    });
    let click = move |_| {
        let is_loading = context.is_loading.get_untracked();
        if !is_loading {
            context.submit();
            return;
        }
        if let Some(on_stop) = on_stop {
            on_stop.run(());
        }
    };
    let stop_glyph = move || {
        let is_shown = context.is_loading.get();
        is_shown.then(|| view! { <StopGlyph /> })
    };
    let send_icon = move || {
        let is_shown = !context.is_loading.get();
        is_shown.then(|| view! { <SendIcon /> })
    };

    view! {
        <Button
            r#type="button"
            variant=variant
            size=size
            disabled=is_disabled
            class=class
            on_click=click
            attr:aria-label=label
        >
            <Swap swap_key=mode>
                {stop_glyph}
                {send_icon}
            </Swap>
        </Button>
    }
}

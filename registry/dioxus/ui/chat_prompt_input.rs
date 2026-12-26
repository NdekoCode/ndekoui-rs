#![allow(dead_code, reason = "a project uses only some of the parts")]

use std::sync::atomic::{AtomicU64, Ordering};

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::SendIcon;
use ndekoui_dioxus::tooltip::OpenChangeReason;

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

const DEFAULT_MAX_HEIGHT: f64 = 240.0;

const MARK_SLOT: &str = "__MARK__";

const FOCUS_ON_CLICK: &str = r#"
const INTERACTIVE_TARGET = 'button, a, input, select, textarea, [role="button"], [role="option"]';
const root = document.querySelector('[data-ndekoui-prompt-input="__MARK__"]');
if (!root || root.__ndekouiFocusesField) {
  return;
}
root.__ndekouiFocusesField = true;
root.addEventListener("click", (event) => {
  if (root.hasAttribute("data-disabled")) {
    return;
  }
  const target = event.target;
  const isElement = target instanceof Element;
  if (isElement && target.closest(INTERACTIVE_TARGET)) {
    return;
  }
  const field = document.querySelector('[data-ndekoui-prompt-field="__MARK__"]');
  field?.focus();
});
"#;

const FIT_HEIGHT: &str = r#"
const [pixels, length] = await dioxus.recv();
const field = document.querySelector('[data-ndekoui-prompt-field="__MARK__"]');
if (!field) {
  return;
}
field.style.height = "auto";
const scrollHeight = field.scrollHeight;
if (pixels !== null) {
  const height = Math.min(scrollHeight, pixels);
  field.style.height = `${height}px`;
  return;
}
field.style.height = `min(${scrollHeight}px, ${length})`;
"#;

static NEXT_INPUT_NUMBER: AtomicU64 = AtomicU64::new(1);

fn next_input_number() -> u64 {
    NEXT_INPUT_NUMBER.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone, Debug, PartialEq)]
pub enum MaxHeight {
    Pixels(f64),
    Css(String),
}

impl Default for MaxHeight {
    fn default() -> Self {
        Self::Pixels(DEFAULT_MAX_HEIGHT)
    }
}

impl MaxHeight {
    fn limit(&self) -> (Option<f64>, Option<String>) {
        match self {
            Self::Pixels(pixels) => (Some(*pixels), None),
            Self::Css(length) => (None, Some(length.clone())),
        }
    }
}

#[derive(Clone, PartialEq)]
struct PromptSettings {
    is_loading: bool,
    disabled: bool,
    max_height: MaxHeight,
    given_value: Option<String>,
}

#[derive(Clone, Copy)]
pub struct PromptInputContext {
    settings: Memo<PromptSettings>,
    internal_value: Signal<String>,
    on_value_change: CopyValue<Option<EventHandler<String>>>,
    on_submit: CopyValue<Option<EventHandler<()>>>,
    number: u64,
    is_root_mounted: Signal<bool>,
    is_field_mounted: Signal<bool>,
}

impl PromptInputContext {
    pub fn is_loading(&self) -> bool {
        self.settings.read().is_loading
    }

    pub fn disabled(&self) -> bool {
        self.settings.read().disabled
    }

    pub fn max_height(&self) -> MaxHeight {
        self.settings.read().max_height.clone()
    }

    pub fn value(&self) -> String {
        let given = self.settings.read().given_value.clone();
        given.unwrap_or_else(|| (self.internal_value)())
    }

    pub fn set_value(&self, next_value: String) {
        let is_controlled = self.settings.peek().given_value.is_some();
        if !is_controlled {
            let mut internal_value = self.internal_value;
            internal_value.set(next_value.clone());
        }
        let on_value_change = *self.on_value_change.peek();
        if let Some(on_value_change) = on_value_change {
            on_value_change.call(next_value);
        }
    }

    pub fn submit(&self) {
        let on_submit = *self.on_submit.peek();
        let Some(on_submit) = on_submit else {
            return;
        };
        on_submit.call(());
    }

    fn root_mark(&self) -> Option<String> {
        let has_mounted = (self.is_root_mounted)();
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    fn field_mark(&self) -> Option<String> {
        let has_mounted = (self.is_field_mounted)();
        if !has_mounted {
            return None;
        }
        let value = self.number.to_string();
        Some(value)
    }

    fn script_of(&self, script: &str) -> String {
        let mark = self.number.to_string();
        script.replace(MARK_SLOT, &mark)
    }
}

fn live_value_of(has_mounted: bool, text: &str) -> Option<String> {
    if !has_mounted {
        return None;
    }
    Some(text.to_string())
}

fn server_text_of(has_mounted: bool, text: &str) -> Option<String> {
    if has_mounted {
        return None;
    }
    if text.is_empty() {
        return None;
    }
    Some(text.to_string())
}

pub fn use_prompt_input() -> PromptInputContext {
    try_use_context::<PromptInputContext>()
        .expect("use_prompt_input must be used within a PromptInput")
}

fn flag_of(is_on: bool) -> Option<&'static str> {
    is_on.then_some("true")
}

#[component]
pub fn PromptInput(
    #[props(default)] is_loading: bool,
    #[props(into)] value: Option<String>,
    on_value_change: Option<EventHandler<String>>,
    #[props(default)] max_height: MaxHeight,
    on_submit: Option<EventHandler<()>>,
    #[props(default)] disabled: bool,
    #[props(into)] class: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let initial_value = value.clone();
    let internal_value = use_signal(|| initial_value.unwrap_or_default());
    let number = use_hook(next_input_number);
    let is_root_mounted = use_signal(|| false);
    let is_field_mounted = use_signal(|| false);
    let settings = use_memo(use_reactive(
        (&is_loading, &disabled, &max_height, &value),
        |(is_loading, disabled, max_height, given_value)| PromptSettings {
            is_loading,
            disabled,
            max_height,
            given_value,
        },
    ));
    let value_change_slot = use_hook(|| CopyValue::new(None));
    let submit_slot = use_hook(|| CopyValue::new(None));
    let mut latest_value_change = value_change_slot;
    latest_value_change.set(on_value_change);
    let mut latest_submit = submit_slot;
    latest_submit.set(on_submit);
    let context = use_context_provider(|| PromptInputContext {
        settings,
        internal_value,
        on_value_change: value_change_slot,
        on_submit: submit_slot,
        number,
        is_root_mounted,
        is_field_mounted,
    });
    let mark = context.root_mark();
    let listen_for_clicks = move || {
        let has_mounted = is_root_mounted();
        if !has_mounted {
            return;
        }
        let script = context.script_of(FOCUS_ON_CLICK);
        document::eval(&script);
    };
    use_effect(listen_for_clicks);
    let mount = move |_| {
        let mut is_root_mounted = is_root_mounted;
        is_root_mounted.set(true);
    };
    let click = move |event: MouseEvent| {
        let Some(onclick) = onclick else {
            return;
        };
        onclick.call(event);
    };
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[
        CONTROL_RECIPE,
        ROOT,
        ROOT_FOCUS,
        ROOT_DISABLED,
        &caller_classes,
    ]);
    let data_disabled = flag_of(disabled);
    let data_loading = flag_of(is_loading);

    rsx! {
        TooltipProvider {
            div {
                "data-slot": "prompt-input",
                "data-disabled": data_disabled,
                "data-loading": data_loading,
                "data-ndekoui-prompt-input": mark,
                class: classes,
                onclick: click,
                onmounted: mount,
                ..attributes,
                {children}
            }
        }
    }
}

#[component]
pub fn PromptInputTextarea(
    #[props(default)] disable_autosize: bool,
    #[props(into)] class: Option<String>,
    onkeydown: Option<EventHandler<KeyboardEvent>>,
    #[props(extends = GlobalAttributes, extends = textarea)] attributes: Vec<Attribute>,
) -> Element {
    let context = use_prompt_input();
    let current_value = context.value();
    let max_height = context.max_height();
    let mark = context.field_mark();
    let fit = use_reactive(
        (&current_value, &max_height, &disable_autosize),
        move |(_, max_height, disable_autosize)| {
            let has_mounted = (context.is_field_mounted)();
            if !has_mounted {
                return;
            }
            if disable_autosize {
                return;
            }
            let script = context.script_of(FIT_HEIGHT);
            let sizing = document::eval(&script);
            let limit = max_height.limit();
            let _ = sizing.send(limit);
        },
    );
    use_effect(fit);
    let mount = move |_| {
        let mut is_field_mounted = context.is_field_mounted;
        is_field_mounted.set(true);
    };
    let change = move |event: FormEvent| {
        let next_value = event.value();
        context.set_value(next_value);
    };
    let key_down = move |event: KeyboardEvent| {
        if let Some(onkeydown) = onkeydown {
            onkeydown.call(event.clone());
        }
        let is_prevented = !event.default_action_enabled();
        if is_prevented {
            return;
        }
        let is_enter = event.key() == Key::Enter;
        let is_new_line = event.modifiers().shift();
        let is_composing = event.is_composing();
        let is_plain_enter = is_enter && !is_new_line;
        let should_submit = is_plain_enter && !is_composing;
        if !should_submit {
            return;
        }
        event.prevent_default();
        context.submit();
    };
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[TEXTAREA, &caller_classes]);
    let is_disabled = context.disabled();
    let has_mounted = (context.is_field_mounted)();
    let live_value = live_value_of(has_mounted, &current_value);
    let server_text = server_text_of(has_mounted, &current_value);

    rsx! {
        Textarea {
            class: classes,
            default_value: server_text,
            rows: "1",
            disabled: is_disabled,
            value: live_value,
            "data-ndekoui-prompt-field": mark,
            oninput: change,
            onkeydown: key_down,
            onmounted: mount,
            attributes,
        }
    }
}

#[component]
pub fn PromptInputActions(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let caller_classes = class.unwrap_or_default();
    let classes = cn(&[ACTIONS, &caller_classes]);

    rsx! {
        div { "data-slot": "prompt-input-actions", class: classes, ..attributes, {children} }
    }
}

#[component]
pub fn PromptInputAction(
    #[props(into)] tooltip: String,
    #[props(default = Side::Top)] side: Side,
    #[props(into)] class: Option<String>,
    #[props(into)] trigger_class: Option<String>,
    onclick: Option<EventHandler<MouseEvent>>,
    open: Option<bool>,
    #[props(default)] default_open: bool,
    on_open_change: Option<Callback<(bool, OpenChangeReason)>>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let context = use_prompt_input();
    let is_disabled = context.disabled();

    rsx! {
        Tooltip { open, default_open, on_open_change,
            TooltipTrigger {
                class: trigger_class,
                disabled: is_disabled,
                onclick,
                attributes,
                {children}
            }
            TooltipContent { side, class, {tooltip} }
        }
    }
}

#[component]
fn StopGlyph() -> Element {
    rsx! {
        span { aria_hidden: "true", class: "size-2.5 rounded-[2px] bg-current" }
    }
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

#[component]
pub fn PromptInputSubmit(
    on_stop: Option<EventHandler<()>>,
    can_submit: Option<bool>,
    #[props(into, default = "Send".to_string())] send_label: String,
    #[props(into, default = "Stop".to_string())] stop_label: String,
    #[props(default)] disabled: bool,
    #[props(default = ButtonVariant::Default)] variant: ButtonVariant,
    #[props(default = ButtonSize::Icon)] size: ButtonSize,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let context = use_prompt_input();
    let is_loading = context.is_loading();
    let value = context.value();
    let has_text = !value.trim().is_empty();
    let has_content = can_submit.unwrap_or(has_text);
    let has_stop = on_stop.is_some();
    let is_stoppable = is_loading && has_stop;
    let is_sendable = !is_loading && has_content;
    let is_actionable = is_stoppable || is_sendable;
    let is_input_disabled = context.disabled();
    let is_blocked = disabled || is_input_disabled;
    let is_disabled = is_blocked || !is_actionable;
    let label = submit_label_of(is_loading, &send_label, &stop_label);
    let mode = submit_mode_of(is_loading);
    let click = move |_| {
        if !is_loading {
            context.submit();
            return;
        }
        if let Some(on_stop) = on_stop {
            on_stop.call(());
        }
    };

    rsx! {
        Button {
            r#type: "button",
            variant,
            size,
            aria_label: label,
            disabled: is_disabled,
            class,
            onclick: click,
            attributes,
            Swap { swap_key: mode,
                if is_loading {
                    StopGlyph {}
                }
                if !is_loading {
                    SendIcon {}
                }
            }
        }
    }
}

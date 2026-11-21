// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
//! A block of code in a chat reply: a header with its language and a copy
//! button, and the code highlighted as Shiki does with the GitHub light and
//! dark themes.

use dioxus::core::Task;
use dioxus::prelude::*;
use ndekoui_dioxus::clipboard::write_text;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::highlight::highlighted_html;
use ndekoui_dioxus::icons::{CheckIcon, CopyIcon};
use ndekoui_dioxus::time::wait_ms;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

const CODE_BLOCK: &str = "not-prose bg-card text-card-foreground hairline-ring ring-border flex w-full flex-col overflow-clip rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

/// Shiki writes both themes as CSS variables on every token; the `dark`
/// class picks which one paints.
const CODE_AREA: &str = "w-full overflow-x-auto font-mono text-[13px] leading-relaxed [&_pre]:min-w-max [&_pre]:bg-transparent [&_pre]:px-4 [&_pre]:py-3 [&_pre]:outline-none [&_.shiki]:text-(--shiki-light) [&_.shiki_span]:text-(--shiki-light) dark:[&_.shiki]:text-(--shiki-dark) dark:[&_.shiki_span]:text-(--shiki-dark)";

const CODE_BLOCK_GROUP: &str = "flex items-center justify-between gap-2 py-1.5 ps-4 pe-1.5";

const CODE_BLOCK_LANGUAGE: &str = "text-muted-foreground font-mono text-xs";

/// The language a block is read in when nothing else is said.
const DEFAULT_LANGUAGE: &str = "tsx";

const COPIED_FOR_MS: u64 = 1600;

fn classes_of(base: &str, caller_class: Option<String>) -> String {
    let caller_classes = caller_class.unwrap_or_default();
    cn(&[base, &caller_classes])
}

/// The card that holds a block of code.
#[component]
pub fn CodeBlock(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(CODE_BLOCK, class);

    rsx! {
        div { "data-slot": "code-block", class: classes, ..attributes, {children} }
    }
}

/// The code, plain on the server and highlighted once the page runs, as
/// ndekoui highlights it after mounting. Languages the highlighter does not
/// read show as plain text.
#[component]
pub fn CodeBlockCode(
    #[props(into)] code: String,
    /// The language of the code.
    #[props(into, default = DEFAULT_LANGUAGE.to_string())]
    language: String,
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
) -> Element {
    let mut is_mounted = use_signal(|| false);
    use_effect(move || is_mounted.set(true));
    let area_class = classes_of(CODE_AREA, class);
    if !is_mounted() {
        return rsx! {
            div {
                "data-slot": "code-block-code",
                class: area_class,
                ..attributes,
                pre {
                    code { "{code}" }
                }
            }
        };
    }
    let highlighted = highlighted_html(&code, &language);

    rsx! {
        div {
            "data-slot": "code-block-code",
            class: area_class,
            dangerous_inner_html: highlighted,
            ..attributes,
        }
    }
}

/// The header row above the code, for its language and actions.
#[component]
pub fn CodeBlockGroup(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(CODE_BLOCK_GROUP, class);

    rsx! {
        div { "data-slot": "code-block-group", class: classes, ..attributes, {children} }
    }
}

/// The name of the code's language, in the header.
#[component]
pub fn CodeBlockLanguage(
    #[props(into)] class: Option<String>,
    #[props(extends = GlobalAttributes)] attributes: Vec<Attribute>,
    children: Element,
) -> Element {
    let classes = classes_of(CODE_BLOCK_LANGUAGE, class);

    rsx! {
        span { "data-slot": "code-block-language", class: classes, ..attributes, {children} }
    }
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy code"
}

fn cancel_reset(mut reset: CopyValue<Option<Task>>) {
    let pending = reset.take();
    if let Some(task) = pending {
        task.cancel();
    }
}

/// Shows the check for a moment, starting the moment over on each copy.
fn flag_copied(mut is_copied: Signal<bool>, mut reset: CopyValue<Option<Task>>) {
    cancel_reset(reset);
    is_copied.set(true);
    let unflag = spawn(async move {
        wait_ms(COPIED_FOR_MS).await;
        is_copied.set(false);
    });
    reset.set(Some(unflag));
}

/// Copies `code`; for a moment its copy icon gives way to a check and its
/// label says "Copied". `on_copy_error` runs when the page refuses to copy.
#[component]
pub fn CodeBlockCopyButton(
    #[props(into)] code: String,
    on_copy_error: Option<EventHandler<()>>,
    #[props(into)] class: Option<String>,
) -> Element {
    let is_copied = use_signal(|| false);
    let reset = use_hook(|| CopyValue::new(None::<Task>));
    use_drop(move || cancel_reset(reset));
    let copied = is_copied();
    let label = copy_label_of(copied);
    let icon_key = copied.to_string();
    let classes = classes_of("text-muted-foreground", class);
    let copy = move |_| {
        let copied_text = code.clone();
        spawn(async move {
            let has_written = write_text(copied_text).await;
            if has_written {
                flag_copied(is_copied, reset);
                return;
            }
            if let Some(on_copy_error) = on_copy_error {
                on_copy_error.call(());
            }
        });
    };

    rsx! {
        Button {
            r#type: "button",
            variant: ButtonVariant::Ghost,
            size: ButtonSize::IconSm,
            aria_label: label,
            onclick: copy,
            class: classes,
            Swap { swap_key: icon_key,
                if copied {
                    CheckIcon { class: "size-3.5" }
                } else {
                    CopyIcon { class: "size-3.5" }
                }
            }
        }
    }
}

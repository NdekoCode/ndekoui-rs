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

const CODE_AREA: &str = "w-full overflow-x-auto font-mono text-[13px] leading-relaxed [&_pre]:min-w-max [&_pre]:bg-transparent [&_pre]:px-4 [&_pre]:py-3 [&_pre]:outline-none [&_.shiki]:text-(--shiki-light) [&_.shiki_span]:text-(--shiki-light) dark:[&_.shiki]:text-(--shiki-dark) dark:[&_.shiki_span]:text-(--shiki-dark)";

const CODE_BLOCK_GROUP: &str = "flex items-center justify-between gap-2 py-1.5 ps-4 pe-1.5";

const CODE_BLOCK_LANGUAGE: &str = "text-muted-foreground font-mono text-xs";

const DEFAULT_LANGUAGE: &str = "tsx";

const COPIED_FOR_MS: u64 = 1600;

fn classes_of(base: &str, caller_class: Option<String>) -> String {
    let caller_classes = caller_class.unwrap_or_default();
    cn(&[base, &caller_classes])
}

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

#[component]
pub fn CodeBlockCode(
    #[props(into)] code: String,
    #[props(into, default = DEFAULT_LANGUAGE.to_string())] language: String,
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

fn flag_copied(mut is_copied: Signal<bool>, mut reset: CopyValue<Option<Task>>) {
    cancel_reset(reset);
    is_copied.set(true);
    let unflag = spawn(async move {
        wait_ms(COPIED_FOR_MS).await;
        is_copied.set(false);
    });
    reset.set(Some(unflag));
}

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

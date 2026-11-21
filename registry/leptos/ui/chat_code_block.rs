// Adapted from prompt-kit (MIT, Copyright (c) 2025 Julien Thibeaut).
//! A block of code in a chat reply: a header with its language and a copy
//! button, and the code highlighted as Shiki does with the GitHub light and
//! dark themes.

use std::time::Duration;

use leptos::prelude::*;
use leptos::task::spawn_local;
use ndekoui_leptos::clipboard::write_text;
use ndekoui_leptos::cn;
use ndekoui_leptos::highlight::highlighted_html;
use ndekoui_leptos::icons::{CheckIcon, CopyIcon};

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

/// A text as a text only when it has one: Leptos writes an empty text as a
/// space on the server.
fn shown_text_of(text: String) -> Option<String> {
    if text.is_empty() {
        return None;
    }
    Some(text)
}

/// The card that holds a block of code.
#[component]
pub fn CodeBlock(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || classes_of(CODE_BLOCK, class.get());

    view! {
        <div data-slot="code-block" class=classes>
            {children()}
        </div>
    }
}

/// The code, plain on the server and highlighted once the page runs, as
/// ndekoui highlights it after mounting. Languages the highlighter does not
/// read show as plain text.
#[component]
pub fn CodeBlockCode(
    #[prop(into)] code: Signal<String>,
    /// The language of the code, `tsx` when it is not given.
    #[prop(into, optional)]
    language: MaybeProp<String>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let is_mounted = RwSignal::new(false);
    Effect::new(move |_| is_mounted.set(true));
    let area_class = move || classes_of(CODE_AREA, class.get());
    let highlighted = Memo::new(move |_| {
        let chosen = language.get();
        let language = chosen.unwrap_or_else(|| DEFAULT_LANGUAGE.to_string());
        code.with(|code| highlighted_html(code, &language))
    });
    let plain_code = move || shown_text_of(code.get());
    let plain = move || {
        view! {
            <div data-slot="code-block-code" class=area_class>
                <pre>
                    <code>{plain_code}</code>
                </pre>
            </div>
        }
    };

    view! {
        <Show when=move || is_mounted.get() fallback=plain>
            <div data-slot="code-block-code" class=area_class inner_html=move || highlighted.get()></div>
        </Show>
    }
}

/// The header row above the code, for its language and actions.
#[component]
pub fn CodeBlockGroup(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || classes_of(CODE_BLOCK_GROUP, class.get());

    view! {
        <div data-slot="code-block-group" class=classes>
            {children()}
        </div>
    }
}

/// The name of the code's language, in the header.
#[component]
pub fn CodeBlockLanguage(
    #[prop(into, optional)] class: MaybeProp<String>,
    children: Children,
) -> impl IntoView {
    let classes = move || classes_of(CODE_BLOCK_LANGUAGE, class.get());

    view! {
        <span data-slot="code-block-language" class=classes>
            {children()}
        </span>
    }
}

fn copy_label_of(is_copied: bool) -> &'static str {
    if is_copied {
        return "Copied";
    }
    "Copy code"
}

fn clear_reset(reset: StoredValue<Option<TimeoutHandle>>) {
    let pending = reset.try_update_value(Option::take).flatten();
    if let Some(handle) = pending {
        handle.clear();
    }
}

/// Shows the check for a moment, starting the moment over on each copy.
fn flag_copied(is_copied: RwSignal<bool>, reset: StoredValue<Option<TimeoutHandle>>) {
    clear_reset(reset);
    is_copied.set(true);
    let unflag = move || is_copied.set(false);
    let delay = Duration::from_millis(COPIED_FOR_MS);
    let started = set_timeout_with_handle(unflag, delay);
    let Ok(handle) = started else {
        return;
    };
    reset.set_value(Some(handle));
}

/// Copies `code`; for a moment its copy icon gives way to a check and its
/// label says "Copied". `on_copy_error` runs when the page refuses to copy.
#[component]
pub fn CodeBlockCopyButton(
    #[prop(into)] code: Signal<String>,
    #[prop(into, optional)] on_copy_error: Option<Callback<()>>,
    #[prop(into, optional)] class: MaybeProp<String>,
) -> impl IntoView {
    let is_copied = RwSignal::new(false);
    let reset = StoredValue::new(None::<TimeoutHandle>);
    on_cleanup(move || clear_reset(reset));
    let label = move || copy_label_of(is_copied.get());
    let icon_key = Signal::derive(move || is_copied.get().to_string());
    let classes = Signal::derive(move || classes_of("text-muted-foreground", class.get()));
    let copy = move |_| {
        let copied_text = code.get_untracked();
        spawn_local(async move {
            let has_written = write_text(&copied_text).await;
            if has_written {
                flag_copied(is_copied, reset);
                return;
            }
            if let Some(on_copy_error) = on_copy_error {
                on_copy_error.run(());
            }
        });
    };
    let icon = move || {
        let copied = is_copied.get();
        if copied {
            return view! { <CheckIcon class="size-3.5" /> }.into_any();
        }
        view! { <CopyIcon class="size-3.5" /> }.into_any()
    };

    view! {
        <Button
            r#type="button"
            variant=ButtonVariant::Ghost
            size=ButtonSize::IconSm
            attr:aria-label=label
            on_click=copy
            class=classes
        >
            <Swap swap_key=icon_key>{icon}</Swap>
        </Button>
    }
}

use leptos::ev;
use leptos::html::{Input, P};
use leptos::prelude::*;
use leptos::wasm_bindgen::{JsCast, JsValue};
use leptos::web_sys::Element;
use leptos::web_sys::js_sys::{Function, JSON, Reflect};
use ndekoui_leptos::file_drop::{File, take_picked_files};
use ndekoui_leptos::icons::{ArrowUpIcon, FileTextIcon, PaperclipIcon, XIcon};
use ndekoui_leptos::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Attachment, EMPTY_PROMPT_HINT, FULL_HINT, ModeId, ModelId};
use super::prompt_keys::{ModeKey, ModelKey};
use super::session::Hint;

const KILOBYTE: f64 = 1024.0;

const MEGABYTE: f64 = KILOBYTE * KILOBYTE;

/// `NUDGE`: motion's `x` keyframes, played once over 0.28 seconds.
const NUDGE_KEYFRAMES: &str = r#"[{"transform":"translateX(0px)","easing":"ease-in-out"},{"transform":"translateX(-4px)","easing":"ease-in-out"},{"transform":"translateX(4px)","easing":"ease-in-out"},{"transform":"translateX(0px)"}]"#;

const NUDGE_TIMING: &str = r#"{"duration":280}"#;

const SHELL: &str = "bg-card hairline-ring ring-foreground/12 has-[textarea:focus-visible]:ring-ring/25 dark:bg-foreground/[0.04] dark:ring-foreground/15 relative flex flex-col rounded-2xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[box-shadow] duration-150 has-[textarea:focus-visible]:ring-[3px]";

const FIELD: &str = "placeholder:text-muted-foreground/75 field-sizing-content max-h-[8lh] min-h-[2lh] resize-none bg-transparent px-1.5 py-1 text-base leading-normal outline-none md:text-sm";

const CHIP: &str = "bg-foreground/[0.05] flex h-7 max-w-full items-center gap-1.5 rounded-lg ps-2 pe-1 text-xs transition-[opacity,scale] duration-200 ease-(--ease-out-strong) starting:scale-95 starting:opacity-0";

const CHIP_REMOVE: &str = "text-muted-foreground hover:bg-foreground/[0.07] hover:text-foreground focus-visible:ring-ring/25 flex size-5 shrink-0 cursor-pointer items-center justify-center rounded-md outline-none focus-visible:ring-[3px] active:scale-[0.97]";

fn hint_text_of(hint: Hint) -> &'static str {
    match hint {
        Hint::None => "",
        Hint::Empty => EMPTY_PROMPT_HINT,
        Hint::Full => FULL_HINT,
    }
}

/// 48 KB, 1.2 MB.
fn format_bytes(bytes: f64) -> String {
    if bytes < MEGABYTE {
        let ratio = bytes / KILOBYTE;
        let rounded = ratio.round();
        let kilobytes = rounded.max(1.0);
        return format!("{kilobytes} KB");
    }
    let megabytes = bytes / MEGABYTE;
    format!("{megabytes:.1} MB")
}

fn described_by_of(has_hint: bool, hint_id: &str) -> Option<String> {
    if has_hint {
        return Some(hint_id.to_string());
    }
    None
}

fn is_send_key(event: &ev::KeyboardEvent) -> bool {
    let is_enter = event.key() == "Enter";
    let is_new_line = event.shift_key();
    let is_composing = event.is_composing();
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

fn attachment_id_of(attachment: &Attachment) -> String {
    attachment.id.clone()
}

/// `element.animate(keyframes, options)`, both written as JSON.
fn animate(element: &Element, keyframes: &str, options: &str) {
    let Ok(keyframes) = JSON::parse(keyframes) else {
        return;
    };
    let Ok(options) = JSON::parse(options) else {
        return;
    };
    let key = JsValue::from_str("animate");
    let Ok(method) = Reflect::get(element, &key) else {
        return;
    };
    let Ok(method) = method.dyn_into::<Function>() else {
        return;
    };
    let _ = method.call2(element, &keyframes, &options);
}

/// A picked file, by its name and its size, with a button that removes it.
#[component]
fn AttachmentChip(attachment: Attachment, on_remove: Callback<String>) -> impl IntoView {
    let remove_label = format!("Remove {}", attachment.name);
    let size = format_bytes(attachment.bytes);
    let id = attachment.id;
    let remove = move |_| on_remove.run(id.clone());
    view! {
        <li class=CHIP>
            <FileTextIcon class="text-muted-foreground size-3.5 shrink-0" />
            <span class="min-w-0 truncate">{attachment.name}</span>
            <span class="text-muted-foreground shrink-0 tabular-nums">{size}</span>
            <button type="button" aria-label=remove_label on:click=remove class=CHIP_REMOVE>
                <XIcon class="size-3" />
            </button>
        </li>
    }
}

/// A refused entry nudges its reason once. Reduced motion keeps it still.
#[component]
fn HintLine(id: String, hint: Signal<Hint>, refusals: Signal<u32>) -> impl IntoView {
    let line = NodeRef::<P>::new();
    let should_reduce_motion = use_prefers_reduced_motion();
    // Effects run after mount, and never on the server: the line nudges as
    // it appears and on each refusal after that.
    Effect::new(move |_| {
        refusals.track();
        if should_reduce_motion.get_untracked() {
            return;
        }
        let Some(element) = line.get_untracked() else {
            return;
        };
        animate(&element, NUDGE_KEYFRAMES, NUDGE_TIMING);
    });
    view! {
        <p node_ref=line id=id class="text-destructive-ink px-1.5 pt-2 text-xs">
            {move || hint_text_of(hint.get())}
        </p>
    }
}

/// Nothing is uploaded here: a picked file is only listed, by its name and
/// its size.
#[component]
pub fn PromptBox(
    #[prop(into)] draft: Signal<String>,
    #[prop(into)] attachments: Signal<Vec<Attachment>>,
    #[prop(into)] model: Signal<ModelId>,
    #[prop(into)] mode: Signal<ModeId>,
    #[prop(into)] hint: Signal<Hint>,
    #[prop(into)] refusals: Signal<u32>,
    #[prop(into)] pressed: Signal<Option<&'static str>>,
    on_type: Callback<String>,
    on_send: Callback<()>,
    on_attach: Callback<Vec<Attachment>>,
    on_detach: Callback<String>,
    on_model_change: Callback<ModelId>,
    on_mode_change: Callback<ModeId>,
) -> impl IntoView {
    let hint_id = StoredValue::new(use_id());
    let picker = NodeRef::<Input>::new();
    let picked_count = StoredValue::new(0_u32);
    let has_hint = Memo::new(move |_| hint.get() != Hint::None);
    let has_attachments = Memo::new(move |_| attachments.with(|list| !list.is_empty()));
    let described_by = move || hint_id.with_value(|id| described_by_of(has_hint.get(), id));
    let invalid_value = move || has_hint.get().to_string();
    let attach_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("attach");
        cn(&["text-muted-foreground", pressed_quiet_of(is_pressed)])
    });
    let send_class = Signal::derive(move || {
        let is_pressed = pressed.get() == Some("send");
        cn(&["ms-auto", pressed_solid_of(is_pressed)])
    });
    let send_from_keys = move |event: ev::KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        on_send.run(());
    };
    let change = move |event: ev::Event| {
        let text = event_target_value(&event);
        on_type.run(text);
    };
    let open_picker = move |_: ev::MouseEvent| {
        let Some(input) = picker.get_untracked() else {
            return;
        };
        input.click();
    };
    let attachment_of = move |file: File| {
        picked_count.update_value(|count| *count += 1);
        let number = picked_count.get_value();
        Attachment {
            id: format!("picked-{number}"),
            name: file.name(),
            bytes: file.size(),
        }
    };
    let attach_picked = move |event: ev::Event| {
        let files = take_picked_files(&event);
        if files.is_empty() {
            return;
        }
        let added = files.into_iter().map(attachment_of).collect();
        on_attach.run(added);
    };
    view! {
        <div data-solid="true" class=SHELL>
            <AnimatedSize>
                <Show when=move || has_attachments.get()>
                    <ul aria-label="Attached files" class="flex flex-wrap gap-1.5 pb-2">
                        <For
                            each=move || attachments.get()
                            key=attachment_id_of
                            let:attachment
                        >
                            <AttachmentChip attachment=attachment on_remove=on_detach />
                        </For>
                    </ul>
                </Show>
            </AnimatedSize>
            <textarea
                data-prompt-field="true"
                prop:value=move || draft.get()
                rows="2"
                aria-label="What the agent should do"
                aria-invalid=invalid_value
                aria-describedby=described_by
                placeholder="Describe a task, or pick one under this field"
                on:input=change
                on:keydown=send_from_keys
                class=FIELD
            ></textarea>
            <div class="flex flex-wrap items-center gap-1.5 pt-2">
                <Button
                    r#type="button"
                    variant=ButtonVariant::Ghost
                    size=ButtonSize::IconSm
                    attr:aria-label="Attach files"
                    on_click=open_picker
                    class=attach_class
                >
                    <PaperclipIcon />
                </Button>
                <input
                    node_ref=picker
                    type="file"
                    multiple=true
                    tabindex="-1"
                    aria-hidden="true"
                    on:change=attach_picked
                    class="sr-only"
                />
                <ModelKey value=model on_value_change=on_model_change />
                <ModeKey value=mode on_value_change=on_mode_change />
                <Button
                    r#type="button"
                    size=ButtonSize::Sm
                    on_click=move |_| on_send.run(())
                    class=send_class
                >
                    "Start"
                    <ArrowUpIcon />
                </Button>
            </div>
            <Show when=move || has_hint.get()>
                <HintLine id=hint_id.get_value() hint=hint refusals=refusals />
            </Show>
        </div>
    }
}

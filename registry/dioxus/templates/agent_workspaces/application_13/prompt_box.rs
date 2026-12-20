use dioxus::prelude::*;
use ndekoui_dioxus::file_drop::use_window_file_drop;
use ndekoui_dioxus::icons::{ArrowUpIcon, FileTextIcon, PaperclipIcon, XIcon};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::data::{Attachment, EMPTY_PROMPT_HINT, FULL_HINT, ModeId, ModelId};
use super::prompt_keys::{ModeKey, ModelKey};
use super::session::Hint;

const KILOBYTE: f64 = 1024.0;

const MEGABYTE: f64 = KILOBYTE * KILOBYTE;

/// Where `NUDGE` takes the id of the hint.
const ID_SLOT: &str = "__ID__";

/// `NUDGE`: shakes the hint once, as motion's `x` keyframes over 0.28
/// seconds.
const NUDGE: &str = r#"
const frames = [
  { transform: "translateX(0px)", easing: "ease-in-out" },
  { transform: "translateX(-4px)", easing: "ease-in-out" },
  { transform: "translateX(4px)", easing: "ease-in-out" },
  { transform: "translateX(0px)" },
];
document.getElementById(__ID__)?.animate(frames, { duration: 280 });
"#;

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

fn is_send_key(event: &KeyboardEvent) -> bool {
    let is_enter = event.key() == Key::Enter;
    let is_new_line = event.modifiers().shift();
    let is_composing = event.is_composing();
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

/// A picked file, by its name and its size, with a button that removes it.
#[component]
fn AttachmentChip(attachment: Attachment, on_remove: EventHandler<String>) -> Element {
    let size = format_bytes(attachment.bytes);
    let id = attachment.id.clone();
    rsx! {
        li { class: CHIP,
            FileTextIcon { class: "text-muted-foreground size-3.5 shrink-0" }
            span { class: "min-w-0 truncate", "{attachment.name}" }
            span { class: "text-muted-foreground shrink-0 tabular-nums", "{size}" }
            button {
                r#type: "button",
                aria_label: "Remove {attachment.name}",
                onclick: move |_| on_remove.call(id.clone()),
                class: CHIP_REMOVE,
                XIcon { class: "size-3" }
            }
        }
    }
}

/// A refused entry nudges its reason once. Reduced motion keeps it still.
#[component]
fn HintLine(id: String, hint: Hint, refusals: u32) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let target = id.clone();
    // Effects run once the page has the render, and never on the server:
    // the line nudges as it appears and on each refusal after that.
    let nudge = use_reactive((&refusals,), move |(_count,)| {
        if should_reduce_motion() {
            return;
        }
        let quoted = format!("{target:?}");
        let source = NUDGE.replace(ID_SLOT, &quoted);
        let _ = document::eval(&source);
    });
    use_effect(nudge);
    rsx! {
        p { id, class: "text-destructive-ink px-1.5 pt-2 text-xs", "{hint_text_of(hint)}" }
    }
}

/// Nothing is uploaded here: a picked file is only listed, by its name and
/// its size.
#[component]
pub fn PromptBox(
    draft: String,
    attachments: Vec<Attachment>,
    model: ModelId,
    mode: ModeId,
    hint: Hint,
    refusals: u32,
    pressed: Option<&'static str>,
    on_type: EventHandler<String>,
    on_send: EventHandler<()>,
    on_attach: EventHandler<Vec<Attachment>>,
    on_detach: EventHandler<String>,
    on_model_change: EventHandler<ModelId>,
    on_mode_change: EventHandler<ModeId>,
) -> Element {
    let hint_id = use_id();
    let picker = use_window_file_drop(true);
    let mut picked_count = use_signal(|| 0_u32);
    let mut is_mounted = use_signal(|| false);
    let has_hint = hint != Hint::None;
    let has_attachments = !attachments.is_empty();
    let described_by = described_by_of(has_hint, &hint_id);
    let is_attach_pressed = pressed == Some("attach");
    let is_send_pressed = pressed == Some("send");
    let attach_class = cn(&["text-muted-foreground", pressed_quiet_of(is_attach_pressed)]);
    let send_class = cn(&["ms-auto", pressed_solid_of(is_send_pressed)]);
    // The server leaves the empty field without a value, as React does;
    // once mounted, the field's value follows the draft.
    let shown_value = is_mounted().then_some(draft);
    let send_from_keys = move |event: KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        on_send.call(());
    };
    let attach_picked = move |event: FormEvent| {
        let files = event.files();
        picker.clear_input();
        if files.is_empty() {
            return;
        }
        let mut added = Vec::new();
        for file in files.iter() {
            let number = *picked_count.peek() + 1;
            picked_count.set(number);
            added.push(Attachment {
                id: format!("picked-{number}"),
                name: file.name(),
                bytes: file.size() as f64,
            });
        }
        on_attach.call(added);
    };
    rsx! {
        div { "data-solid": "true", class: SHELL,
            AnimatedSize {
                if has_attachments {
                    ul {
                        aria_label: "Attached files",
                        class: "flex flex-wrap gap-1.5 pb-2",
                        for attachment in attachments {
                            AttachmentChip {
                                key: "{attachment.id}",
                                attachment: attachment.clone(),
                                on_remove: on_detach,
                            }
                        }
                    }
                }
            }
            textarea {
                "data-prompt-field": "true",
                value: shown_value,
                rows: "2",
                aria_label: "What the agent should do",
                aria_invalid: "{has_hint}",
                aria_describedby: described_by,
                placeholder: "Describe a task, or pick one under this field",
                oninput: move |event| on_type.call(event.value()),
                onkeydown: send_from_keys,
                onmounted: move |_| is_mounted.set(true),
                class: FIELD,
            }
            div { class: "flex flex-wrap items-center gap-1.5 pt-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Attach files",
                    onclick: move |_| picker.open_picker(),
                    class: attach_class,
                    PaperclipIcon {}
                }
                input {
                    r#type: "file",
                    multiple: true,
                    tabindex: "-1",
                    aria_hidden: "true",
                    class: "sr-only",
                    "data-ndekoui-file-input": picker.input_mark(),
                    onmounted: move |event| picker.on_mounted(event),
                    onchange: attach_picked,
                }
                ModelKey { value: model, on_value_change: on_model_change }
                ModeKey { value: mode, on_value_change: on_mode_change }
                Button {
                    r#type: "button",
                    size: ButtonSize::Sm,
                    onclick: move |_| on_send.call(()),
                    class: send_class,
                    "Start"
                    ArrowUpIcon {}
                }
            }
            if has_hint {
                HintLine { id: hint_id, hint, refusals }
            }
        }
    }
}

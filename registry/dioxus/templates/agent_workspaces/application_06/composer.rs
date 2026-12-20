use dioxus::prelude::*;
use ndekoui_dioxus::file_drop::FileData;
use ndekoui_dioxus::icons::{ArrowUpIcon, HourglassIcon, PaperclipIcon};
use ndekoui_dioxus::{cn, use_id, use_prefers_reduced_motion};

use crate::components::lib::demonstration::{pressed_quiet_of, pressed_solid_of};
use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::Swap;

use super::chips::{AttachmentChip, SkillChip, ToolChip};
use super::data::{
    Attachment, AttachmentKind, Effort, FULL_HINT, QUEUE_FULL_HINT, SkillId, ToolId,
};
use super::effort_ramp::EffortRamp;
use super::queue_tray::QueueTray;
use super::session::{Hint, Outgoing};
use super::tools_menu::ToolsMenu;

const SHELL: &str = "bg-card hairline-ring ring-foreground/12 has-[textarea:focus-visible]:ring-ring/25 dark:bg-foreground/[0.04] dark:ring-foreground/15 relative flex flex-col rounded-2xl p-2 shadow-[0_1px_2px_rgb(0_0_0/0.05)] transition-[box-shadow] duration-150 has-[textarea:focus-visible]:ring-[3px]";

const FIELD: &str = "placeholder:text-muted-foreground/75 field-sizing-content max-h-[8lh] min-h-[2lh] resize-none bg-transparent px-1.5 py-1 text-base leading-normal outline-none md:text-[13px]";

/// Opens the file picker, or empties it once its files are read so the
/// same file can be picked again. It takes the picker's mark and what to
/// do.
const PICKER: &str = r#"
const [mark, action] = await dioxus.recv();
const input = document.querySelector(`[data-ndekoui-file-input="${mark}"]`);
if (!input) {
  return;
}
if (action === "open") {
  input.click();
  return;
}
input.value = "";
"#;

/// The nudge of a refused request, as motion's `x` keyframes over 0.28
/// seconds.
const NUDGE: &str = r#"
const selector = await dioxus.recv();
const hint = document.querySelector(selector);
if (!hint || !hint.animate) {
  return;
}
const keyframes = [0, -4, 4, 0].map((x) => ({ transform: `translateX(${x}px)` }));
hint.animate(keyframes, { duration: 280, easing: "ease-in-out" });
"#;

fn hint_text_of(hint: Hint) -> &'static str {
    match hint {
        Hint::None => "",
        Hint::Attachments => FULL_HINT,
        Hint::Queue => QUEUE_FULL_HINT,
    }
}

fn kind_of(file: &FileData) -> AttachmentKind {
    let media_type = file.content_type().unwrap_or_default();
    if media_type.starts_with("image/") {
        return AttachmentKind::Photo;
    }
    AttachmentKind::File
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

fn send_label_of(is_busy: bool) -> &'static str {
    if is_busy {
        return "Queue the message";
    }
    "Send the message"
}

fn send_key_of(is_busy: bool) -> &'static str {
    if is_busy {
        return "queue";
    }
    "send"
}

fn run_picker(mark: &str, action: &'static str) {
    let script = document::eval(PICKER);
    let _ = script.send((mark.to_string(), action));
}

/// Why the composer refused, nudged each time it refuses again.
#[component]
fn HintLine(id: String, hint: Hint) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let selector = format!("[id=\"{id}\"]");
    let mut is_mounted = use_signal(|| false);
    // Effects run after mount, and never on the server.
    use_effect(move || {
        if !is_mounted() {
            return;
        }
        if *should_reduce_motion.peek() {
            return;
        }
        let script = document::eval(NUDGE);
        let _ = script.send(selector.clone());
    });

    rsx! {
        p {
            id,
            onmounted: move |_| is_mounted.set(true),
            class: "text-destructive-ink px-1.5 pt-2 text-xs",
            "{hint_text_of(hint)}"
        }
    }
}

/// Nothing is uploaded here: a picked file is only listed, by its name and
/// its size.
#[component]
pub fn Composer(
    draft: String,
    placeholder: &'static str,
    can_send: bool,
    is_busy: bool,
    attachments: Vec<Attachment>,
    tool_ids: Vec<ToolId>,
    skill_ids: Vec<SkillId>,
    effort: Effort,
    queue: Vec<Outgoing>,
    hint: Hint,
    refusals: u32,
    #[props(!optional)] pressed: Option<&'static str>,
    on_draft_change: EventHandler<String>,
    on_send: EventHandler<()>,
    on_attach: EventHandler<Vec<Attachment>>,
    on_detach: EventHandler<String>,
    on_toggle_tool: EventHandler<ToolId>,
    on_toggle_skill: EventHandler<SkillId>,
    on_effort_change: EventHandler<Effort>,
    on_remove_queued: EventHandler<usize>,
) -> Element {
    let hint_id = use_id();
    let picker_mark = use_id();
    let mut picked_count = use_signal(|| 0_usize);
    let mut is_mounted = use_signal(|| false);
    let has_hint = hint != Hint::None;
    let has_queue = !queue.is_empty();
    let chip_count = attachments.len() + tool_ids.len() + skill_ids.len();
    let has_chips = chip_count > 0;
    let attach_press = pressed_quiet_of(pressed == Some("attach"));
    let attach_class = cn(&["text-muted-foreground", attach_press]);
    let send_press = pressed_solid_of(pressed == Some("send"));
    let send_class = cn(&["ms-auto", send_press]);
    let described_by = described_by_of(has_hint, &hint_id);
    // The server leaves the empty field without a value, as React does;
    // once mounted, the field's value follows the draft.
    let shown_value = is_mounted().then_some(draft);
    // The picker's mark is written once the page runs, as React writes none.
    let shown_mark = is_mounted().then(|| picker_mark.clone());
    let open_mark = picker_mark.clone();

    let send_from_keys = move |event: KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        if can_send {
            on_send.call(());
        }
    };
    let attach_picked = move |event: FormEvent| {
        let files = event.files();
        if files.is_empty() {
            return;
        }
        let mut picked = Vec::new();
        for file in &files {
            picked_count += 1;
            let count = picked_count();
            let attachment = Attachment {
                id: format!("picked-{count}"),
                kind: kind_of(file),
                name: file.name(),
                bytes: file.size(),
            };
            picked.push(attachment);
        }
        on_attach.call(picked);
        run_picker(&picker_mark, "clear");
    };

    rsx! {
        div { class: SHELL,
            AnimatedSize {
                if has_queue {
                    QueueTray { queue, on_remove: on_remove_queued }
                }
            }
            AnimatedSize {
                if has_chips {
                    ul {
                        "aria-label": "Added to this message",
                        class: "flex flex-wrap gap-1.5 pb-2",
                        for attachment in attachments {
                            AttachmentChip {
                                key: "{attachment.id}",
                                attachment: attachment.clone(),
                                on_remove: on_detach,
                            }
                        }
                        for id in tool_ids.iter().copied() {
                            ToolChip {
                                key: "{id:?}",
                                tool_id: id,
                                on_remove: on_toggle_tool,
                            }
                        }
                        for id in skill_ids.iter().copied() {
                            SkillChip {
                                key: "{id:?}",
                                skill_id: id,
                                on_remove: on_toggle_skill,
                            }
                        }
                    }
                }
            }
            textarea {
                "data-composer-field": "true",
                value: shown_value,
                rows: "2",
                aria_label: "Message to the agent",
                aria_invalid: "{has_hint}",
                aria_describedby: described_by,
                placeholder,
                oninput: move |event| on_draft_change.call(event.value()),
                onkeydown: send_from_keys,
                onmounted: move |_| is_mounted.set(true),
                class: FIELD,
            }
            div { class: "flex flex-wrap items-center gap-1 pt-2",
                Button {
                    r#type: "button",
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Attach photos or files",
                    onclick: move |_| run_picker(&open_mark, "open"),
                    class: attach_class,
                    PaperclipIcon {}
                }
                input {
                    r#type: "file",
                    multiple: true,
                    tabindex: "-1",
                    aria_hidden: "true",
                    "data-ndekoui-file-input": shown_mark,
                    onchange: attach_picked,
                    class: "sr-only",
                }
                ToolsMenu {
                    tool_ids: tool_ids.clone(),
                    skill_ids: skill_ids.clone(),
                    is_pressed: pressed == Some("tools"),
                    on_toggle_tool,
                    on_toggle_skill,
                }
                EffortRamp {
                    value: effort,
                    is_pressed: pressed == Some("effort"),
                    on_value_change: on_effort_change,
                }
                Button {
                    r#type: "button",
                    size: ButtonSize::Icon,
                    aria_label: send_label_of(is_busy),
                    disabled: !can_send,
                    onclick: move |_| on_send.call(()),
                    class: send_class,
                    Swap { swap_key: send_key_of(is_busy),
                        if is_busy {
                            HourglassIcon {}
                        } else {
                            ArrowUpIcon {}
                        }
                    }
                }
            }
            if has_hint {
                for refusal in [refusals] {
                    HintLine { key: "{refusal}", id: hint_id.clone(), hint }
                }
            }
        }
    }
}

/// Said in place of the composer on a session that only shows a summary.
#[component]
pub fn ReadOnlyNote(on_new_session: EventHandler<()>) -> Element {
    rsx! {
        div { class: "bg-foreground/[0.04] flex flex-wrap items-center gap-x-3 gap-y-1.5 rounded-2xl px-3 py-2 text-[13px]",
            p { class: "text-muted-foreground min-w-0 flex-1",
                "This session is read only. Start a new one to write."
            }
            Button {
                r#type: "button",
                size: ButtonSize::Sm,
                variant: ButtonVariant::Outline,
                onclick: move |_| on_new_session.call(()),
                "New session"
            }
        }
    }
}

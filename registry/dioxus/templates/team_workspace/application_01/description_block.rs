use dioxus::prelude::*;
use ndekoui_dioxus::icons::{PencilIcon, PlusIcon};

use crate::components::ui::animated_size::AnimatedSize;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::textarea::Textarea;

fn push_paragraph(paragraphs: &mut Vec<String>, lines: &[&str]) {
    let joined = lines.join("\n");
    let trimmed = joined.trim();
    if trimmed.is_empty() {
        return;
    }
    paragraphs.push(trimmed.to_string());
}

/// The text cut at its blank lines, as React splits it on `\n\s*\n`.
fn paragraphs_of(text: &str) -> Vec<String> {
    let mut paragraphs = Vec::new();
    let mut lines: Vec<&str> = Vec::new();
    for line in text.split('\n') {
        let is_blank = line.trim().is_empty();
        if is_blank {
            push_paragraph(&mut paragraphs, &lines);
            lines.clear();
            continue;
        }
        lines.push(line);
    }
    push_paragraph(&mut paragraphs, &lines);
    paragraphs
}

fn is_save_key(event: &KeyboardEvent) -> bool {
    let modifiers = event.modifiers();
    let is_command = modifiers.meta() || modifiers.ctrl();
    let is_enter = event.key() == Key::Enter;
    is_command && is_enter
}

/// Moves the focus to the field that just mounted, as the editor opens.
fn focus_mounted(event: MountedEvent) {
    spawn(async move {
        let _ = event.set_focus(true).await;
    });
}

/// The task's description, read as paragraphs and edited in place; Cmd or
/// Ctrl and Enter saves, Escape puts the text back.
#[component]
pub fn DescriptionBlock(paragraphs: Vec<String>, on_save: EventHandler<Vec<String>>) -> Element {
    let mut is_editing = use_signal(|| false);
    let mut draft = use_signal(String::new);
    let is_empty = paragraphs.is_empty();
    let is_reading = !is_editing();
    let shows_text = is_reading && !is_empty;
    let shows_add = is_reading && is_empty;
    let joined = paragraphs.join("\n\n");
    let mut start_editing = move |text: String| {
        draft.set(text);
        is_editing.set(true);
    };
    let mut cancel = move || is_editing.set(false);
    let mut save = move || {
        let saved = paragraphs_of(&draft.peek());
        on_save.call(saved);
        is_editing.set(false);
    };
    let handle_key_down = move |event: KeyboardEvent| {
        if event.key() == Key::Escape {
            event.prevent_default();
            event.stop_propagation();
            cancel();
            return;
        }
        if !is_save_key(&event) {
            return;
        }
        event.prevent_default();
        save();
    };
    let edit_text = joined.clone();
    let double_click_text = joined.clone();
    let add_text = joined;
    rsx! {
        section { aria_label: "Description",
            div { class: "flex h-7 items-center justify-between gap-2",
                h3 { class: "text-[13px] font-medium", "Description" }
                if shows_text {
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: move |_| start_editing(edit_text.clone()),
                        class: "text-muted-foreground",
                        PencilIcon {}
                        "Edit"
                    }
                }
            }
            AnimatedSize { class: "mt-2",
                if shows_text {
                    div {
                        ondoubleclick: move |_| start_editing(double_click_text.clone()),
                        class: "flex flex-col gap-3 text-sm leading-relaxed text-pretty",
                        for paragraph in paragraphs.iter() {
                            p { key: "{paragraph}", "{paragraph}" }
                        }
                    }
                }
                if shows_add {
                    button {
                        r#type: "button",
                        onclick: move |_| start_editing(add_text.clone()),
                        class: "text-muted-foreground hover:text-foreground focus-visible:ring-ring/25 inline-flex h-7 cursor-pointer items-center gap-1 rounded-md text-[13px] outline-none focus-visible:ring-[3px]",
                        PlusIcon { class: "size-3.5" }
                        "Add a description"
                    }
                }
                if is_editing() {
                    div { class: "flex flex-col gap-2",
                        Textarea {
                            value: draft(),
                            on_value_change: move |text: String| draft.set(text),
                            onkeydown: handle_key_down,
                            onmounted: focus_mounted,
                            aria_label: "Description",
                            placeholder: "What needs to happen, and why",
                            class: "min-h-28 text-base leading-relaxed md:text-sm",
                        }
                        div { class: "flex items-center justify-end gap-2",
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                onclick: move |_| cancel(),
                                "Cancel"
                            }
                            Button {
                                size: ButtonSize::Sm,
                                onclick: move |_| save(),
                                "Save"
                            }
                        }
                    }
                }
            }
        }
    }
}

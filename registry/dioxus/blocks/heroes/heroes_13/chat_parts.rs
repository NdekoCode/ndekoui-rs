use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ArrowUpIcon, MessageCircleIcon};

use crate::components::lib::agent_run::CallStatus;
use crate::components::lib::brand_logos::BrandSlug;
use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::lib::words::words_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::brand_tile::{BrandTile, BrandTileSize};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::call_status::CallStatusMark;
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::ui::streamed_text::{StreamedWords, shown_count_of, use_revealed_count};

use super::chat_session::{Phase, WORD_MS, is_answering};
use super::data::{ASSISTANT_NAME, ExchangeId, PERSON_NAME, SUGGESTIONS, exchange_of};

const FIELD_SHELL: &str = "bg-card hairline-ring ring-foreground/12 rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.05)] dark:bg-foreground/[0.04] dark:ring-foreground/15";

const FIELD_LAYOUT: &str = "has-[textarea:focus-visible]:ring-ring/25 flex items-end gap-2 p-2 transition-[box-shadow] duration-150 has-[textarea:focus-visible]:ring-[3px]";

const TOOL_ROW: &str =
    "bg-foreground/[0.04] flex h-9 items-center gap-2 rounded-lg ps-1 pe-2.5 text-xs";

const TOOL_ARRIVAL: &str = "transition-[opacity] duration-300 ease-(--ease-out-strong) starting:opacity-0 motion-safe:starting:translate-y-1";

const TEXTAREA: &str = "placeholder:text-muted-foreground/75 min-h-12 flex-1 resize-none bg-transparent px-1.5 py-1 text-base leading-normal outline-none md:text-[13px]";

fn status_word_of(phase: Phase) -> Option<&'static str> {
    if phase == Phase::Thinking {
        return Some("Thinking");
    }
    if phase == Phase::Reading {
        return Some("Reading your apps");
    }
    None
}

fn tool_status_of(index: usize, tools_shown: usize) -> CallStatus {
    if index < tools_shown {
        return CallStatus::Done;
    }
    CallStatus::Running
}

/// While the apps are read, the tools shown so far and the one at work.
fn shown_tool_count_of(phase: Phase, tools_shown: usize, tool_count: usize) -> usize {
    if phase != Phase::Reading {
        return tool_count;
    }
    let with_running = tools_shown + 1;
    with_running.min(tool_count)
}

#[component]
pub fn EmptyThread() -> Element {
    rsx! {
        div { class: "text-muted-foreground m-auto flex flex-col items-center gap-3 p-6 text-center text-[13px]",
            span { class: "keycap-3d flex size-9 items-center justify-center rounded-lg",
                MessageCircleIcon {}
            }
            p { class: "max-w-56 text-pretty", "Ask about your calendar, your mail or your notes" }
        }
    }
}

#[component]
pub fn PersonMessage(text: String) -> Element {
    rsx! {
        div { class: "flex items-end justify-end gap-2",
            p { class: "bg-foreground/[0.06] max-w-[85%] rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed text-pretty",
                "{text}"
            }
            Avatar {
                class: "size-7 shrink-0",
                seed: PERSON_NAME,
                role: "img",
                aria_label: PERSON_NAME,
            }
        }
    }
}

#[component]
fn StatusLine(#[props(into)] word: String) -> Element {
    rsx! {
        p { class: "text-muted-foreground flex h-6 items-center gap-2 text-[13px]",
            span {
                aria_hidden: "true",
                class: "bg-primary size-1.5 animate-pulse rounded-full",
            }
            Swap { swap_key: word.clone(), "{word}" }
        }
    }
}

#[component]
fn ToolRow(brand: BrandSlug, label: &'static str, status: CallStatus) -> Element {
    let classes = cn(&[TOOL_ROW, TOOL_ARRIVAL]);

    rsx! {
        li { class: classes,
            BrandTile { brand, size: BrandTileSize::Lg }
            span { class: "min-w-0 flex-1 truncate", "{label}" }
            CallStatusMark { status }
        }
    }
}

#[component]
fn ToolList(exchange_id: ExchangeId, tools_shown: usize, phase: Phase) -> Element {
    let tools = exchange_of(exchange_id).tools;
    let count = shown_tool_count_of(phase, tools_shown, tools.len());
    let shown_tools = &tools[..count];

    rsx! {
        ul { aria_label: "Apps read", class: "flex flex-col gap-1.5",
            for (index, tool) in shown_tools.iter().enumerate() {
                ToolRow {
                    key: "{tool.label}",
                    brand: tool.brand,
                    label: tool.label,
                    status: tool_status_of(index, tools_shown),
                }
            }
        }
    }
}

#[component]
fn Answer(text: &'static str, phase: Phase, is_active: bool) -> Element {
    let words = words_of(text);
    let total = words.len();
    let is_streaming = phase == Phase::Streaming;
    let is_running = is_streaming && is_active;
    let count = use_revealed_count(total, is_running, WORD_MS, 1);
    let shown = shown_count_of(is_streaming, count, total);

    rsx! {
        p { class: "text-sm leading-relaxed text-pretty",
            StreamedWords { words, shown, is_streaming }
        }
    }
}

fn has_answer_in(phase: Phase) -> bool {
    let is_streaming = phase == Phase::Streaming;
    let is_done = phase == Phase::Done;
    is_streaming || is_done
}

#[component]
pub fn AssistantTurn(
    exchange_id: ExchangeId,
    phase: Phase,
    tools_shown: usize,
    is_active: bool,
) -> Element {
    let exchange = exchange_of(exchange_id);
    let status_word = status_word_of(phase);
    let has_status_word = status_word.is_some();
    let word = status_word.unwrap_or_default();
    let has_tools = !exchange.tools.is_empty();
    let has_answer = has_answer_in(phase);

    rsx! {
        div { class: "flex items-start gap-2.5",
            MeshTile {
                seed: ASSISTANT_NAME,
                size: MeshTileSize::Lg,
                class: "mt-0.5",
            }
            div { class: "flex min-w-0 flex-1 flex-col gap-2",
                p { class: "text-xs font-medium", "{ASSISTANT_NAME}" }
                if has_status_word {
                    StatusLine { word }
                }
                if has_tools {
                    ToolList { exchange_id, tools_shown, phase }
                }
                if has_answer {
                    Answer { text: exchange.answer, phase, is_active }
                }
            }
        }
    }
}

#[component]
pub fn Suggestions(phase: Phase, on_ask: EventHandler<ExchangeId>) -> Element {
    let is_busy = is_answering(phase);

    rsx! {
        ul { aria_label: "Questions to try", class: "flex flex-wrap gap-1.5",
            for suggestion in SUGGESTIONS.iter() {
                li { key: "{suggestion.label}",
                    Button {
                        r#type: "button",
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Sm,
                        disabled: is_busy,
                        focusable_when_disabled: true,
                        onclick: move |_| on_ask.call(suggestion.exchange_id),
                        class: "h-7 text-xs",
                        "{suggestion.label}"
                    }
                }
            }
        }
    }
}

fn is_send_key(event: &KeyboardEvent) -> bool {
    let is_enter = event.key() == Key::Enter;
    let is_new_line = event.modifiers().shift();
    let is_composing = event.is_composing();
    let is_plain_enter = is_enter && !is_new_line;
    is_plain_enter && !is_composing
}

#[component]
pub fn Composer(
    draft: String,
    can_send: bool,
    is_demonstrating: bool,
    pressed: Option<&'static str>,
    on_draft_change: EventHandler<String>,
    on_send: EventHandler<()>,
) -> Element {
    let mut is_mounted = use_signal(|| false);
    // The server leaves the empty field without a value, as React does;
    // once mounted, the field's value follows the draft.
    let shown_value = is_mounted().then_some(draft);
    let is_send_pressed = pressed == Some("send");
    let send_class = pressed_solid_of(is_send_pressed);
    let classes = cn(&[FIELD_SHELL, FIELD_LAYOUT]);
    let handle_keys = move |event: KeyboardEvent| {
        if !is_send_key(&event) {
            return;
        }
        event.prevent_default();
        if can_send {
            on_send.call(());
        }
    };

    rsx! {
        div { class: classes,
            textarea {
                value: shown_value,
                rows: "2",
                readonly: is_demonstrating,
                aria_label: "Message to Murmura",
                placeholder: "Ask about your day",
                oninput: move |event| on_draft_change.call(event.value()),
                onkeydown: handle_keys,
                onmounted: move |_| is_mounted.set(true),
                class: TEXTAREA,
            }
            Button {
                r#type: "button",
                size: ButtonSize::Icon,
                aria_label: "Send the message",
                disabled: !can_send,
                onclick: move |_| on_send.call(()),
                class: send_class,
                ArrowUpIcon {}
            }
        }
    }
}

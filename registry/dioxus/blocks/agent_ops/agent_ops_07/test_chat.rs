use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ArrowUpIcon, BotIcon, CheckIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::lib::demonstration::pressed_solid_of;
use crate::components::ui::button::{Button, ButtonSize};
use crate::components::ui::input::Input;
use crate::components::ui::streamed_text::{StreamedWords, use_revealed_count};

use super::session::{ChatTurn, TurnRole};

const WORD_MS: u32 = 48;

const LIST: &str = "bg-foreground/[0.03] dark:bg-foreground/[0.05] flex h-72 flex-col overflow-y-auto rounded-xl p-3";

const PERSON_BUBBLE: &str = "bg-foreground/[0.06] max-w-[85%] rounded-2xl rounded-ee-md px-3.5 py-2 text-sm leading-relaxed";

const TOOL_LINE: &str = "text-muted-foreground flex items-center gap-1.5 text-xs transition-opacity duration-300 starting:opacity-0";

const AGENT_TILE: &str = "gem-plate inline-flex size-6 shrink-0 items-center justify-center rounded-md [--gem:var(--primary)]";

const SCROLL_TO_END: &str = r#"
const mark = await dioxus.recv();
const list = document.querySelector(`[data-ndekoui-chat="${mark}"]`);
if (list) {
  list.scrollTop = list.scrollHeight;
}
"#;

fn words_of(text: &str) -> Vec<String> {
    let words = text.split(' ').map(String::from);
    words.collect()
}

fn scroll_to_end(mark: String) {
    let script = document::eval(SCROLL_TO_END);
    let _ = script.send(mark);
}

/// Only this text changes while the reply streams, word by word.
#[component]
fn StreamedReply(text: String, is_active: bool) -> Element {
    let words = words_of(&text);
    let total = words.len();
    let count = use_revealed_count(total, is_active, WORD_MS, 1);

    rsx! {
        p { class: "text-sm leading-relaxed",
            span { class: "sr-only", "{text}" }
            span { "aria-hidden": "true",
                StreamedWords { words, shown: count, keeps_place: false }
            }
        }
    }
}

#[component]
fn AgentTile() -> Element {
    rsx! {
        span { "aria-hidden": "true", class: AGENT_TILE,
            BotIcon { class: "size-3.5" }
        }
    }
}

#[component]
fn TurnRow(turn: ChatTurn, is_active: bool, should_stream: bool) -> Element {
    if turn.role == TurnRole::Person {
        return rsx! {
            li { class: "flex justify-end",
                p { class: PERSON_BUBBLE, "{turn.text}" }
            }
        };
    }

    rsx! {
        li { class: "flex items-start gap-2.5",
            AgentTile {}
            div { class: "flex min-w-0 flex-1 flex-col gap-1.5",
                if let Some(tool) = turn.tool {
                    p { class: TOOL_LINE,
                        CheckIcon { class: "text-success-foreground size-3.5 shrink-0" }
                        "{tool}"
                    }
                }
                if should_stream {
                    StreamedReply { text: turn.text.clone(), is_active }
                }
                if !should_stream {
                    p { class: "text-sm leading-relaxed", "{turn.text}" }
                }
            }
        }
    }
}

/// The replies are canned: nothing is sent to a model.
#[component]
pub fn TestChat(
    agent_name: String,
    turns: Vec<ChatTurn>,
    draft: String,
    is_answering: bool,
    /// False while the block is off screen: the reply stops streaming until
    /// it is back.
    is_active: bool,
    should_reduce_motion: bool,
    #[props(!optional)] pressed: Option<&'static str>,
    on_draft_change: EventHandler<String>,
    on_send: EventHandler<()>,
) -> Element {
    let field_id = use_id();
    let label_for = field_id.clone();
    let list_mark = use_id();
    let mut is_list_mounted = use_signal(|| false);
    let turn_count = turns.len();
    let is_empty = turn_count == 0;
    let has_text = !draft.trim().is_empty();
    let can_send = has_text && !is_answering;
    let should_stream = !should_reduce_motion;
    let is_send_pressed = pressed == Some("send");
    let send_class = cn(&["shrink-0", pressed_solid_of(is_send_pressed)]);
    // Set once the list is on the page, so the server writes no mark.
    let shown_mark = is_list_mounted().then(|| list_mark.clone());
    // Effects run once the page has the render, and never on the server.
    let follow = use_reactive(
        (&turn_count, &is_answering, &shown_mark),
        move |(_turn_count, _is_answering, shown_mark)| {
            let Some(mark) = shown_mark else {
                return;
            };
            scroll_to_end(mark);
        },
    );
    use_effect(follow);
    let submit = move |event: FormEvent| {
        event.prevent_default();
        on_send.call(());
    };

    rsx! {
        div { class: "flex flex-col gap-3",
            div {
                class: LIST,
                "data-ndekoui-chat": shown_mark,
                onmounted: move |_| is_list_mounted.set(true),
                if is_empty {
                    p { class: "text-muted-foreground m-auto max-w-xs text-center text-[13px]",
                        "Ask what a customer would ask. The replies are canned for this demo: nothing is sent to a model."
                    }
                }
                ul {
                    aria_label: "Test conversation",
                    class: "flex flex-col gap-3",
                    for turn in turns.iter() {
                        TurnRow {
                            key: "{turn.id}",
                            turn: turn.clone(),
                            is_active,
                            should_stream,
                        }
                    }
                }
                if is_answering {
                    p { class: "text-muted-foreground flex items-center gap-2 pt-3 text-xs",
                        span {
                            "aria-hidden": "true",
                            class: "bg-primary size-1.5 animate-pulse rounded-full",
                        }
                        "{agent_name} is thinking"
                    }
                }
            }
            form { onsubmit: submit, class: "flex items-center gap-2",
                label { r#for: label_for, class: "sr-only", "Message to test the agent" }
                Input {
                    id: field_id,
                    autocomplete: "off",
                    placeholder: "Ask as a customer",
                    value: draft,
                    on_value_change: move |text: String| on_draft_change.call(text),
                }
                Button {
                    r#type: "submit",
                    size: ButtonSize::Icon,
                    aria_label: "Send the message",
                    disabled: !can_send,
                    class: send_class,
                    ArrowUpIcon {}
                }
            }
        }
    }
}

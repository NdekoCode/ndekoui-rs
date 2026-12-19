use dioxus::prelude::*;
use ndekoui_dioxus::cn;

use crate::components::lib::demonstration::pressed_quiet_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::drawn_check::{
    DrawnCheck, DrawnCheckEntrance, DrawnCheckPace, DrawnCheckTone,
};

use super::data::{CONVERSATIONS, Conversation, TOPICS, Topic, TopicId};
use super::session::{LiveById, SendStatus};

const ROW: &str = "focus-visible:ring-ring/25 flex w-full cursor-pointer items-start gap-2.5 rounded-lg px-2.5 py-2 text-start transition-[background-color,scale] duration-150 outline-none focus-visible:ring-[3px]";

const ITEM: &str = "transition-opacity duration-300";

const TOPIC_DOT: &str = "size-1.5 shrink-0 rounded-full";

/// Moves the focus from the focused row to the row whose id it receives,
/// in the same list.
const FOCUS_ROW: &str = r#"
const id = await dioxus.recv();
const list = document.activeElement?.closest("nav");
list?.querySelector(`[data-row="${id}"]`)?.focus();
"#;

fn row_tone_of(is_selected: bool) -> &'static str {
    if is_selected {
        return "bg-foreground/[0.07]";
    }
    "hover:bg-foreground/[0.04]"
}

fn current_of(is_selected: bool) -> Option<&'static str> {
    if is_selected {
        return Some("true");
    }
    None
}

/// A handled row steps back where it stands. It never leaves its place in
/// the list.
fn dim_of(is_handled: bool) -> &'static str {
    if is_handled {
        return "opacity-55";
    }
    "opacity-100"
}

/// Only what is urgent wears a colour: the other topics are told apart by
/// their name.
fn topic_dot_of(topic: TopicId) -> &'static str {
    if topic == TopicId::Urgent {
        return "bg-destructive";
    }
    "bg-foreground/25"
}

fn conversations_word_of(count: usize) -> &'static str {
    if count == 1 {
        return "conversation";
    }
    "conversations"
}

fn conversations_of(topic: TopicId) -> Vec<&'static Conversation> {
    let kept = CONVERSATIONS
        .iter()
        .filter(|conversation| conversation.topic == topic);
    kept.collect()
}

fn is_handled_in(live: &LiveById, id: &str) -> bool {
    let found = live.get(id);
    found.is_some_and(|conversation| conversation.status == SendStatus::Handled)
}

fn is_row_pressed(pressed: Option<&'static str>, id: &str) -> bool {
    let press_key = format!("row-{id}");
    pressed == Some(press_key.as_str())
}

/// The rows in the order the list shows them: topic by topic.
fn row_order() -> Vec<&'static str> {
    let rows = TOPICS.iter().flat_map(|topic| conversations_of(topic.id));
    let ids = rows.map(|conversation| conversation.id);
    ids.collect()
}

/// The row `step` away from the row of `id`, when there is one.
fn neighbour_of(id: &str, step: isize) -> Option<&'static str> {
    let order = row_order();
    let index = order.iter().position(|candidate| *candidate == id)?;
    let target = index.checked_add_signed(step)?;
    order.get(target).copied()
}

fn arrow_step_of(key: &Key) -> Option<isize> {
    if *key == Key::ArrowDown {
        return Some(1);
    }
    if *key == Key::ArrowUp {
        return Some(-1);
    }
    None
}

/// Up and Down walk the rows across the topics, as one list. Past the
/// first or the last row the key is left to the page.
fn move_from(event: KeyboardEvent, id: &'static str) {
    let key = event.key();
    let Some(step) = arrow_step_of(&key) else {
        return;
    };
    let Some(target) = neighbour_of(id, step) else {
        return;
    };
    event.prevent_default();
    let script = document::eval(FOCUS_ROW);
    let _ = script.send(target);
}

/// A row draws again only when what it shows changes, so a key typed in
/// the draft of one conversation draws nothing in the list.
#[component]
fn ConversationRow(
    conversation: &'static Conversation,
    is_handled: bool,
    is_selected: bool,
    is_pressed: bool,
    on_open: EventHandler<&'static str>,
) -> Element {
    let id = conversation.id;
    let item_class = cn(&[ITEM, dim_of(is_handled)]);
    let tone = row_tone_of(is_selected);
    let press = pressed_quiet_of(is_pressed);
    let row_class = cn(&[ROW, tone, press]);
    rsx! {
        li { class: item_class,
            button {
                r#type: "button",
                "data-row": id,
                aria_current: current_of(is_selected),
                onclick: move |_| on_open.call(id),
                onkeydown: move |event| move_from(event, id),
                class: row_class,
                Avatar { seed: conversation.customer, class: "mt-0.5 size-7" }
                span { class: "flex min-w-0 flex-1 flex-col",
                    span { class: "flex items-center gap-2",
                        span { class: "min-w-0 flex-1 truncate text-[13px] leading-5 font-medium",
                            "{conversation.customer}"
                        }
                        span { class: "text-muted-foreground shrink-0 text-xs tabular-nums",
                            "{conversation.received_ago}"
                        }
                    }
                    span { class: "truncate text-[13px] leading-5", "{conversation.subject}" }
                    span { class: "text-muted-foreground truncate text-xs", "{conversation.reason}" }
                }
                span { class: "flex size-[18px] shrink-0 items-center justify-center self-center",
                    if is_handled {
                        DrawnCheck {
                            tone: DrawnCheckTone::Success,
                            entrance: DrawnCheckEntrance::DrawInView,
                            pace: DrawnCheckPace::Calm,
                        }
                    }
                }
                if is_handled {
                    span { class: "sr-only", "Handled" }
                }
            }
        }
    }
}

/// One topic: its name and count, then its conversations.
#[component]
fn TopicSection(
    topic: &'static Topic,
    live: LiveById,
    selected_id: &'static str,
    #[props(!optional)] pressed: Option<&'static str>,
    on_open: EventHandler<&'static str>,
) -> Element {
    let conversations = conversations_of(topic.id);
    let count = conversations.len();
    let dot_class = cn(&[TOPIC_DOT, topic_dot_of(topic.id)]);
    let counted = format!(" {}", conversations_word_of(count));
    rsx! {
        section { class: "flex flex-col gap-0.5",
            h2 { class: "text-muted-foreground flex h-6 items-center gap-2 px-2.5 text-xs font-medium",
                span { aria_hidden: "true", class: dot_class }
                "{topic.label}"
                span { class: "tabular-nums",
                    "{count}"
                    span { class: "sr-only", "{counted}" }
                }
            }
            ul { class: "flex flex-col gap-px",
                for conversation in conversations {
                    ConversationRow {
                        key: "{conversation.id}",
                        conversation,
                        is_handled: is_handled_in(&live, conversation.id),
                        is_selected: conversation.id == selected_id,
                        is_pressed: is_row_pressed(pressed, conversation.id),
                        on_open,
                    }
                }
            }
        }
    }
}

/// The conversations under their topic, each row with why it was sorted
/// there and a check once it is handled.
#[component]
pub fn InboxList(
    live: LiveById,
    selected_id: &'static str,
    #[props(!optional)] pressed: Option<&'static str>,
    on_open: EventHandler<&'static str>,
) -> Element {
    rsx! {
        nav { aria_label: "Conversations", class: "flex w-full flex-col gap-4",
            for topic in TOPICS.iter() {
                TopicSection {
                    key: "{topic.label}",
                    topic,
                    live: live.clone(),
                    selected_id,
                    pressed,
                    on_open,
                }
            }
        }
    }
}

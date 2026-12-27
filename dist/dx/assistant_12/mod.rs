use dioxus::prelude::*;

use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{SendIcon, UserRoundIcon, XIcon};

use crate::components::avatar::{Avatar, AvatarFallback};
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;
use crate::components::mesh_tile::{MeshTile, MeshTileSize};

use self::parts::bubble::{Bubble, Thinking};
use self::parts::panel::{ENTER, HINT, PanelCard, WELL, use_delay, use_steps};

const QUEUE_MS: u64 = 1_300;

const REPLY_MS: u64 = 1_600;

const AHEAD: usize = 3;

const SUMMARY: [(&str, &str); 3] = [
    ("Order", "2042, one lamp"),
    ("Problem", "The base arrived cracked"),
    ("Already tried", "Photo sent, refund refused by the form"),
];

const REPLIES: [&str; 2] = [
    "I have your photo here, no need to send it again. A new base leaves today.",
    "Keep the cracked one, you do not have to send it back.",
];

const BOT_REPLY: &str = "I am back. Your order 2042 now shows a new base on its way.";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Bot,
    Waiting,
    Person,
    Returned,
}

#[derive(Clone, PartialEq)]
struct Message {
    is_mine: bool,
    text: String,
}

fn message(is_mine: bool, text: &str) -> Message {
    Message {
        is_mine,
        text: text.to_string(),
    }
}

fn first_messages() -> Vec<Message> {
    vec![
        message(
            true,
            "The lamp came with a cracked base and the form refuses a refund.",
        ),
        message(
            false,
            "The form only takes parcels that were not opened, so I cannot approve this one. A person can.",
        ),
    ]
}

fn queue_line_of(ahead: usize) -> String {
    match ahead {
        0 => "You are next".to_string(),
        1 => "One person before you".to_string(),
        _ => format!("{ahead} people before you"),
    }
}

fn header_of(phase: Phase) -> (&'static str, &'static str) {
    match phase {
        Phase::Person => ("Ida Holm", "Support, a person"),
        Phase::Waiting => ("Assistant", "Looking for a person"),
        _ => ("Assistant", "Automatic replies"),
    }
}

fn reply_for(phase: Phase, answered: usize) -> &'static str {
    if phase == Phase::Person {
        return REPLIES[answered % REPLIES.len()];
    }
    "I can look up orders and answer simple questions. For the refund, ask for a person."
}

#[component]
pub fn Assistant12() -> Element {
    let mut phase = use_signal(|| Phase::Bot);
    let mut ahead = use_signal(|| AHEAD);
    let mut messages = use_signal(first_messages);
    let mut answered = use_signal(|| 0_usize);
    let mut draft = use_signal(String::new);
    let mut is_queued = use_signal(|| false);
    let mut is_typing = use_signal(|| false);
    let step = phase();
    let (name, role_line) = header_of(step);
    let is_person = step == Phase::Person;
    let has_draft = !draft.read().trim().is_empty();

    use_steps(is_queued, QUEUE_MS, move || {
        let left = *ahead.peek();
        if left > 0 {
            ahead.set(left - 1);
            return;
        }
        is_queued.set(false);
        phase.set(Phase::Person);
        messages.write().push(message(
            false,
            "Hello, Ida here. I read the summary, so you can skip the story.",
        ));
    });
    use_delay(is_typing, REPLY_MS, move || {
        is_typing.set(false);
        let text = reply_for(*phase.peek(), *answered.peek());
        if *phase.peek() == Phase::Person {
            answered += 1;
        }
        messages.write().push(message(false, text));
    });
    let send = move |event: FormEvent| {
        event.prevent_default();
        let text = draft.peek().trim().to_string();
        let is_busy = *is_typing.peek();
        if text.is_empty() || is_busy {
            return;
        }
        messages.write().push(message(true, &text));
        draft.set(String::new());
        is_typing.set(true);
    };
    let ask_person = move |_| {
        ahead.set(AHEAD);
        phase.set(Phase::Waiting);
        is_queued.set(true);
    };
    let leave_queue = move |_| {
        is_queued.set(false);
        phase.set(Phase::Bot);
    };
    let end = move |_| {
        is_typing.set(false);
        answered.set(0);
        phase.set(Phase::Returned);
        messages.write().push(message(false, BOT_REPLY));
    };

    rsx! {
        PanelCard {
            class: "max-w-md",
            title: "Help with an order",
            note: "Simulated queue and replies.",
            div { class: "flex items-center gap-2.5",
                if is_person {
                    Avatar { seed: "ida-holm", class: "size-8",
                        AvatarFallback { "IH" }
                    }
                } else {
                    MeshTile { seed: "order-assistant", size: MeshTileSize::Sm }
                }
                div { "aria-live": "polite", class: "min-w-0 flex-1",
                    p { class: "text-[13px] font-medium", "{name}" }
                    p { class: HINT, "{role_line}" }
                }
                if is_person {
                    Button { size: ButtonSize::Sm, variant: ButtonVariant::Outline, onclick: end, "End this chat" }
                }
                if step == Phase::Bot || step == Phase::Returned {
                    Button { size: ButtonSize::Sm, variant: ButtonVariant::Outline, onclick: ask_person,
                        UserRoundIcon {}
                        "Talk to a person"
                    }
                }
            }
            div { class: "flex max-h-80 min-h-48 flex-col-reverse overflow-y-auto",
                div { "aria-live": "polite", class: "flex flex-col gap-3",
                    for (index, entry) in messages.read().iter().enumerate() {
                        Bubble { key: "{index}", is_mine: entry.is_mine, "{entry.text}" }
                    }
                    if is_typing() {
                        Thinking { label: "{name} is writing" }
                    }
                }
            }
            if step == Phase::Waiting {
                div { class: cn(&[WELL, ENTER, "flex flex-col gap-3 p-3"]),
                    div { class: "flex items-center justify-between gap-2",
                        span { role: "status", class: "text-[13px] font-medium tabular-nums", {queue_line_of(ahead())} }
                        Button { size: ButtonSize::Sm, variant: ButtonVariant::Ghost, onclick: leave_queue,
                            XIcon {}
                            "Leave the queue"
                        }
                    }
                    p { class: HINT, "The person will read this first:" }
                    dl { class: "grid grid-cols-[5.5rem_minmax(0,1fr)] gap-y-1 text-xs",
                        for (label, value) in SUMMARY {
                            dt { key: "{label}", class: "text-muted-foreground", "{label}" }
                            dd { "{value}" }
                        }
                    }
                }
            }
            form { class: "flex gap-1.5", onsubmit: send,
                Input {
                    value: draft(),
                    aria_label: "Message to {name}",
                    placeholder: "Write a message",
                    on_value_change: move |next: String| draft.set(next),
                }
                Button {
                    r#type: "submit",
                    size: ButtonSize::Icon,
                    aria_label: "Send message",
                    disabled: !has_draft || is_typing(),
                    focusable_when_disabled: true,
                    SendIcon {}
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

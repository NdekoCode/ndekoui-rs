use dioxus::prelude::*;

use ndekoui_dioxus::icons::{MessageCircleIcon, MinusIcon, SendIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::input::Input;
use crate::components::mesh_tile::{MeshTile, MeshTileSize};
use crate::components::page_moves::focus_on;

use self::parts::bubble::{Bubble, Thinking};

use self::parts::panel::{focus_on_mount, use_delay};

const REPLY_MS: u64 = 1_500;

const STAGE: &str = "bg-background hairline-ring ring-border relative h-[30rem] w-full min-w-0 max-w-3xl overflow-hidden rounded-xl";

const PANEL: &str = "surface-raised absolute right-3 bottom-3 left-3 flex h-96 origin-bottom-right flex-col overflow-hidden rounded-xl transition-[opacity,scale,translate] duration-200 ease-(--ease-out-strong) motion-reduce:transition-opacity sm:left-auto sm:w-80";

const LAUNCHER: &str = "absolute right-4 bottom-4 transition-[opacity,scale] duration-200 ease-(--ease-out-strong) motion-reduce:transition-opacity";

const REPLIES: [&str; 3] = [
    "The invoice for June went out on the third. It is still open.",
    "I can write a reminder. You read it before it leaves.",
    "Two other invoices are due this week. Both are under the usual amount.",
];

#[derive(Clone, PartialEq)]
struct Message {
    is_mine: bool,
    text: String,
}

fn first_messages() -> Vec<Message> {
    vec![Message {
        is_mine: false,
        text: "Ask me about anything on this page. You can fold me away while I work.".to_string(),
    }]
}

fn next_reply(messages: &[Message]) -> &'static str {
    let asked = messages.iter().filter(|message| message.is_mine).count();
    let position = asked.saturating_sub(1);
    REPLIES[position % REPLIES.len()]
}

fn panel_class_of(is_open: bool) -> String {
    if is_open {
        return PANEL.to_string();
    }
    cn(&[
        PANEL,
        "pointer-events-none translate-y-2 scale-95 opacity-0 motion-reduce:translate-y-0 motion-reduce:scale-100",
    ])
}

fn launcher_class_of(is_open: bool) -> String {
    if is_open {
        return cn(&[LAUNCHER, "pointer-events-none scale-90 opacity-0"]);
    }
    LAUNCHER.to_string()
}

fn launcher_label_of(unread: usize, is_thinking: bool) -> String {
    if unread > 0 {
        return count_of(unread, "new reply", Some("new replies"));
    }
    if is_thinking {
        return "Writing a reply".to_string();
    }
    "Ask about this page".to_string()
}

const ROWS: [(&str, &str, &str); 5] = [
    ("Halden Prints", "Due 3 July", "$420"),
    ("Oak and Pine", "Due 5 July", "$96"),
    ("Studio Fjord", "Paid", "$310"),
    ("Nordlys Paper", "Due 9 July", "$184"),
    ("Mill Street Cafe", "Paid", "$75"),
];

#[component]
pub fn Assistant01() -> Element {
    let mut is_open = use_signal(|| true);
    let mut messages = use_signal(first_messages);
    let mut draft = use_signal(String::new);
    let mut is_thinking = use_signal(|| false);
    let mut unread = use_signal(|| 0_usize);
    let id = use_id();
    let launcher = use_signal(|| id);
    let open = is_open();
    let thinking = is_thinking();
    let has_draft = !draft.read().trim().is_empty();

    use_delay(is_thinking, REPLY_MS, move || {
        let text = next_reply(&messages.peek()).to_string();
        messages.write().push(Message {
            is_mine: false,
            text,
        });
        is_thinking.set(false);
        if !*is_open.peek() {
            unread += 1;
        }
    });

    let send = move |event: FormEvent| {
        event.prevent_default();
        let text = draft.peek().trim().to_string();
        let is_busy = *is_thinking.peek();
        if text.is_empty() || is_busy {
            return;
        }
        messages.write().push(Message {
            is_mine: true,
            text,
        });
        draft.set(String::new());
        is_thinking.set(true);
    };
    let mut hide = move || {
        is_open.set(false);
        focus_on(&launcher.peek());
    };
    let show = move |_| {
        unread.set(0);
        is_open.set(true);
    };

    rsx! {
        div { class: STAGE,
            div { class: "flex flex-col gap-4 p-5",
                h3 { class: "text-sm font-medium", "Invoices" }
                ul { class: "flex flex-col gap-1",
                    for (name, state, amount) in ROWS {
                        li { key: "{name}", class: "bg-foreground/[0.03] flex items-center gap-3 rounded-lg px-3 py-2.5 text-[13px]",
                            span { class: "min-w-0 flex-1 truncate", "{name}" }
                            span { class: "text-muted-foreground text-xs", "{state}" }
                            span { class: "w-12 text-right tabular-nums", "{amount}" }
                        }
                    }
                }
            }
            div { class: launcher_class_of(open), inert: open.then_some(true),
                Button { id: launcher.peek().clone(), size: ButtonSize::Lg, onclick: show, aria_expanded: "false",
                    MessageCircleIcon {}
                    span { "aria-live": "polite", {launcher_label_of(unread(), thinking)} }
                }
            }
            section {
                "aria-label": "Assistant",
                inert: (!open).then_some(true),
                class: panel_class_of(open),
                onkeydown: move |event: KeyboardEvent| {
                    if event.key() == Key::Escape {
                        hide();
                    }
                },
                header { class: "flex items-center gap-2.5 px-3 pt-3 pb-2",
                    MeshTile { seed: "page-assistant", size: MeshTileSize::Sm }
                    div { class: "min-w-0 flex-1",
                        p { class: "text-[13px] font-medium", "Assistant" }
                        p { class: "text-muted-foreground text-xs", "Reading: Invoices" }
                    }
                    Button {
                        size: ButtonSize::IconSm,
                        variant: ButtonVariant::Ghost,
                        aria_label: "Fold the assistant away",
                        onclick: move |_| hide(),
                        MinusIcon {}
                    }
                }
                div { class: "flex min-h-0 flex-1 flex-col-reverse overflow-y-auto px-3 py-2",
                    div { "aria-live": "polite", class: "flex flex-col gap-3",
                        for (index, message) in messages.read().iter().enumerate() {
                            Bubble { key: "{index}", is_mine: message.is_mine, "{message.text}" }
                        }
                        if thinking {
                            Thinking { label: "Writing" }
                        }
                    }
                }
                form { class: "flex gap-1.5 p-3", onsubmit: send,
                    if open {
                        Input {
                            value: draft(),
                            aria_label: "Message",
                            placeholder: "Ask about these invoices",
                            onmounted: focus_on_mount,
                            on_value_change: move |next: String| draft.set(next),
                        }
                    }
                    Button {
                        r#type: "submit",
                        size: ButtonSize::Icon,
                        class: "ms-auto",
                        aria_label: "Send message",
                        disabled: !has_draft || thinking,
                        focusable_when_disabled: true,
                        SendIcon {}
                    }
                }
                p { class: "text-muted-foreground px-3 pb-2.5 text-xs", "Simulated replies." }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

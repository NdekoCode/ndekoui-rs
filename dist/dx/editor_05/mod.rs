use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, MessageSquareIcon, RotateCcwIcon};

use crate::components::words::count_of;
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::segments::{Segment, Segments};
use crate::components::textarea::Textarea;

use self::parts::surface::{CARD, ENTER};

const PASSAGE: &str = "focus-visible:ring-ring/30 cursor-pointer rounded-[3px] outline-none transition-colors duration-150 hover:bg-foreground/[0.05] focus-visible:ring-[3px] data-noted:bg-warning/15 data-noted:hover:bg-warning/25 data-active:bg-warning/35 data-active:hover:bg-warning/35";

const THREAD: &str = "bg-card hairline-ring ring-border flex flex-col gap-2.5 rounded-lg p-3 transition-shadow duration-150 data-active:shadow-md data-active:shadow-black/5 data-active:ring-foreground/20";

const PASSAGES: [&str; 7] = [
    "The reading room opens in March, after the floor has dried.",
    "Forty seats, two long tables, and one quiet corner without power outlets.",
    "Visitors register once and keep the same card for the year.",
    "Phones stay in the lockers.",
    "Groups of more than eight ask for a slot a week before.",
    "We close at nine on weekdays and at five on Sundays.",
    "Late returns cost nothing, but we write to you every week until the book is back.",
];

const PARAGRAPHS: [std::ops::Range<usize>; 3] = [0..2, 2..5, 5..7];

const ME: &str = "Mira Solberg";

#[derive(Clone, Debug, PartialEq)]
struct Message {
    author: &'static str,
    text: String,
}

#[derive(Clone, Debug, PartialEq)]
struct Thread {
    passage: usize,
    messages: Vec<Message>,
    is_resolved: bool,
}

fn message_of(author: &'static str, text: &str) -> Message {
    Message {
        author,
        text: text.trim().to_string(),
    }
}

fn first_threads() -> Vec<Thread> {
    vec![
        Thread {
            passage: 1,
            messages: vec![
                message_of("Ilan Brandt", "Is it forty with the chairs along the wall?"),
                message_of(
                    "Noor Haddad",
                    "Thirty six without them. I would write thirty six.",
                ),
            ],
            is_resolved: false,
        },
        Thread {
            passage: 3,
            messages: vec![message_of(
                "Noor Haddad",
                "Can we say where the lockers are?",
            )],
            is_resolved: false,
        },
    ]
}

fn add_message(threads: &mut Vec<Thread>, passage: usize, text: &str) {
    let message = message_of(ME, text);
    let found = threads.iter_mut().find(|thread| thread.passage == passage);
    if let Some(thread) = found {
        thread.messages.push(message);
        thread.is_resolved = false;
        return;
    }
    threads.push(Thread {
        passage,
        messages: vec![message],
        is_resolved: false,
    });
    threads.sort_by_key(|thread| thread.passage);
}

fn resolve(threads: &mut [Thread], passage: usize, is_resolved: bool) {
    let found = threads.iter_mut().find(|thread| thread.passage == passage);
    if let Some(thread) = found {
        thread.is_resolved = is_resolved;
    }
}

fn passages_with(threads: &[Thread], is_resolved: bool) -> Vec<usize> {
    let kept = threads
        .iter()
        .filter(|thread| thread.is_resolved == is_resolved);
    kept.map(|thread| thread.passage).collect()
}

fn thread_segments(open: usize, resolved: usize) -> Vec<Segment> {
    vec![
        Segment::new("open", format!("Open {open}")),
        Segment::new("resolved", format!("Resolved {resolved}")),
    ]
}

fn empty_text_of(is_resolved: bool) -> &'static str {
    match is_resolved {
        true => "No resolved comment yet.",
        false => "Every comment is resolved. Press a sentence to start a new one.",
    }
}

fn is_enter(key: &str, has_shift: bool) -> bool {
    key == "Enter" && !has_shift
}

#[component]
fn ReplyForm(label: &'static str, action: &'static str, on_send: EventHandler<String>) -> Element {
    let mut draft = use_signal(String::new);
    let is_blank = draft.read().trim().is_empty();
    let mut send = move || {
        let text = draft.take();
        if text.trim().is_empty() {
            return;
        }
        on_send.call(text);
    };
    rsx! {
        form {
            class: "flex flex-col gap-2",
            onsubmit: move |event| {
                event.prevent_default();
                send();
            },
            Textarea {
                class: "min-h-9 py-1.5 text-[13px]",
                rows: "1",
                aria_label: label,
                placeholder: label,
                value: draft(),
                on_value_change: move |next: String| draft.set(next),
                onkeydown: move |event: KeyboardEvent| {
                    let is_sent = is_enter(&event.key().to_string(), event.modifiers().shift());
                    if is_sent {
                        event.prevent_default();
                        send();
                    }
                },
            }
            if !is_blank {
                Button { r#type: "submit", size: ButtonSize::Sm, class: cn(&["self-end", ENTER]), {action} }
            }
        }
    }
}

#[component]
fn ThreadCard(
    thread: Thread,
    is_active: bool,
    on_focus: EventHandler<usize>,
    on_reply: EventHandler<String>,
    on_resolve: EventHandler<bool>,
) -> Element {
    let passage = thread.passage;
    let is_resolved = thread.is_resolved;
    rsx! {
        li {
            class: cn(&[THREAD, ENTER]),
            "data-active": is_active.then_some("true"),
            onclick: move |_| on_focus.call(passage),
            onfocusin: move |_| on_focus.call(passage),
            p { class: "text-muted-foreground border-warning line-clamp-1 border-l-2 pl-2 text-xs", {PASSAGES[passage]} }
            for (index, message) in thread.messages.iter().enumerate() {
                div { key: "{index}", class: "flex gap-2",
                    Avatar { seed: message.author, class: "size-5" }
                    div { class: "flex min-w-0 flex-col",
                        span { class: "text-xs font-medium", {message.author} }
                        span { class: "text-[13px] break-words", "{message.text}" }
                    }
                }
            }
            if is_resolved {
                Button {
                    variant: ButtonVariant::Outline,
                    size: ButtonSize::Sm,
                    class: "self-start",
                    onclick: move |_| on_resolve.call(false),
                    RotateCcwIcon {}
                    "Open again"
                }
            } else {
                ReplyForm { label: "Reply", action: "Send reply", on_send: move |text| on_reply.call(text) }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::Sm,
                    class: "text-muted-foreground self-start",
                    onclick: move |_| on_resolve.call(true),
                    CheckIcon {}
                    "Resolve"
                }
            }
        }
    }
}

#[component]
pub fn Editor05() -> Element {
    let mut threads = use_signal(first_threads);
    let mut active = use_signal(|| Some(1_usize));
    let mut tab = use_signal(|| "open".to_string());
    let open = passages_with(&threads.read(), false);
    let resolved = passages_with(&threads.read(), true);
    let shows_resolved = tab() == "resolved";
    let shown: Vec<Thread> = threads()
        .into_iter()
        .filter(|thread| thread.is_resolved == shows_resolved)
        .collect();
    let new_passage =
        active().filter(|passage| !open.contains(passage) && !resolved.contains(passage));
    let resolved_passages = resolved.clone();
    let pick = move |passage: usize| {
        let is_resolved = resolved_passages.contains(&passage);
        let next_tab = match is_resolved {
            true => "resolved",
            false => "open",
        };
        active.set(Some(passage));
        tab.set(next_tab.to_string());
    };
    rsx! {
        section { aria_label: "Commented text", class: cn(&[CARD, "grid w-full max-w-4xl md:grid-cols-[1fr_19rem]"]),
            div { class: "flex flex-col gap-4 p-6",
                h3 { class: "text-lg font-semibold", "House rules, second draft" }
                for (index, range) in PARAGRAPHS.into_iter().enumerate() {
                    p { key: "{index}", class: "text-sm leading-7",
                        for passage in range {
                            span {
                                key: "{passage}",
                                role: "button",
                                tabindex: "0",
                                class: PASSAGE,
                                "data-noted": open.contains(&passage).then_some("true"),
                                "data-active": (active() == Some(passage)).then_some("true"),
                                aria_pressed: "{active() == Some(passage)}",
                                onclick: {
                                    let mut pick = pick.clone();
                                    move |_| pick(passage)
                                },
                                onkeydown: {
                                    let mut pick = pick.clone();
                                    move |event: KeyboardEvent| {
                                        if event.key() == Key::Enter {
                                            pick(passage);
                                        }
                                    }
                                },
                                {PASSAGES[passage]}
                            }
                            " "
                        }
                    }
                }
            }
            aside { aria_label: "Comments", class: "bg-foreground/[0.03] flex flex-col gap-3 rounded-b-xl p-3 md:rounded-l-none md:rounded-r-xl",
                Segments {
                    label: "Comments shown",
                    value: tab(),
                    segments: thread_segments(open.len(), resolved.len()),
                    on_value_change: move |next| tab.set(next),
                }
                if let Some(passage) = new_passage {
                    div { key: "new-{passage}", class: cn(&[THREAD, ENTER]), "data-active": "true",
                        p { class: "text-muted-foreground border-warning line-clamp-1 border-l-2 pl-2 text-xs", {PASSAGES[passage]} }
                        ReplyForm {
                            label: "Comment on this sentence",
                            action: "Add comment",
                            on_send: move |text: String| {
                                add_message(&mut threads.write(), passage, &text);
                                tab.set("open".to_string());
                            },
                        }
                    }
                }
                if shown.is_empty() && new_passage.is_none() {
                    div { class: "text-muted-foreground flex flex-col items-center gap-2 px-4 py-10 text-center text-[13px] text-pretty",
                        MessageSquareIcon { class: "size-4" }
                        {empty_text_of(shows_resolved)}
                    }
                }
                ul { class: "flex flex-col gap-2",
                    for thread in shown {
                        ThreadCard {
                            key: "{thread.passage}",
                            is_active: active() == Some(thread.passage),
                            on_focus: move |passage| active.set(Some(passage)),
                            on_reply: move |text: String| add_message(&mut threads.write(), thread.passage, &text),
                            on_resolve: move |is_resolved| resolve(&mut threads.write(), thread.passage, is_resolved),
                            thread: thread.clone(),
                        }
                    }
                }
                p { class: "text-muted-foreground mt-auto text-xs tabular-nums", role: "status",
                    {count_of(open.len(), "open comment", None)}
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

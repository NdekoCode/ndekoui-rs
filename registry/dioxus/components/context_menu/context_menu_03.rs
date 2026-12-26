use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{
    HeartIcon, PinIcon, PinOffIcon, QuoteIcon, ThumbsUpIcon, Trash2Icon, XIcon,
};

use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::context_menu::{
    ContextMenu, ContextMenuContent, ContextMenuItem, ContextMenuItemVariant, ContextMenuSeparator,
    ContextMenuTrigger,
};
use crate::components::ui::input::Input;

const CARD: &str = "bg-card hairline-ring ring-border flex w-full min-w-0 max-w-md flex-col gap-3 rounded-xl p-4 shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const BUBBLE: &str = "focus-visible:ring-ring/25 data-popup-open:bg-foreground/[0.08] w-fit max-w-full rounded-xl px-3 py-2 text-[13px] transition-colors duration-150 outline-none focus-visible:ring-[3px]";

const MINE: &str = "bg-primary/[0.1]";

const THEIRS: &str = "bg-foreground/[0.05]";

const REACTION: &str = "bg-foreground/[0.06] inline-flex h-5 items-center gap-1 rounded-sm px-1.5 text-xs tabular-nums transition-[scale,opacity] duration-150 ease-(--ease-out-strong) starting:scale-75 starting:opacity-0 motion-reduce:transition-none";

const ME: &str = "You";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reaction {
    Like,
    Love,
}

#[derive(Clone, Debug, PartialEq)]
struct Message {
    id: u32,
    author: &'static str,
    text: String,
    quote: Option<String>,
    reaction: Option<Reaction>,
    is_pinned: bool,
}

fn message_of(id: u32, author: &'static str, text: &str) -> Message {
    Message {
        id,
        author,
        text: text.to_string(),
        quote: None,
        reaction: None,
        is_pinned: false,
    }
}

fn first_messages() -> Vec<Message> {
    vec![
        message_of(
            1,
            "Imani Sorel",
            "The venue confirmed the terrace for Thursday.",
        ),
        message_of(2, ME, "Great, I will send the guest count tonight."),
        message_of(
            3,
            "Oskar Lindt",
            "They need it before 6 pm, with the two vegan menus.",
        ),
    ]
}

fn next_id_of(messages: &[Message]) -> u32 {
    let highest = messages.iter().map(|message| message.id).max();
    highest.unwrap_or_default() + 1
}

fn toggled_of(current: Option<Reaction>, picked: Reaction) -> Option<Reaction> {
    if current == Some(picked) {
        return None;
    }
    Some(picked)
}

fn side_of(author: &str) -> &'static str {
    if author == ME {
        return "flex-row-reverse";
    }
    "flex-row"
}

fn tone_of(author: &str) -> &'static str {
    if author == ME {
        return MINE;
    }
    THEIRS
}

fn pin_label_of(is_pinned: bool) -> &'static str {
    if is_pinned {
        return "Unpin";
    }
    "Pin to the top"
}

fn reaction_icon_of(reaction: Reaction) -> Element {
    match reaction {
        Reaction::Like => rsx! {
            ThumbsUpIcon { class: "size-3" }
        },
        Reaction::Love => rsx! {
            HeartIcon { class: "size-3" }
        },
    }
}

#[component]
fn MessageRow(
    message: Message,
    on_react: EventHandler<Reaction>,
    on_quote: EventHandler<()>,
    on_pin: EventHandler<()>,
    on_delete: EventHandler<()>,
) -> Element {
    let is_mine = message.author == ME;
    let pin_label = pin_label_of(message.is_pinned);
    rsx! {
        li { class: cn(&["flex items-end gap-2", side_of(message.author)]),
            Avatar { seed: message.author, class: "size-6 shrink-0" }
            ContextMenu {
                ContextMenuTrigger { class: "flex max-w-[80%] min-w-0 flex-col gap-1",
                    div { tabindex: "0", class: cn(&[BUBBLE, tone_of(message.author)]),
                        p { class: "text-muted-foreground flex items-center gap-1 text-xs",
                            "{message.author}"
                            if message.is_pinned {
                                PinIcon { class: "size-3" }
                                span { class: "sr-only", "Pinned" }
                            }
                        }
                        if let Some(quote) = message.quote.clone() {
                            p { class: "border-foreground/20 text-muted-foreground my-1 truncate border-s-2 ps-2 text-xs",
                                "{quote}"
                            }
                        }
                        p { class: "text-pretty", "{message.text}" }
                    }
                    if let Some(reaction) = message.reaction {
                        span { class: cn(&[REACTION, "w-fit"]),
                            {reaction_icon_of(reaction)}
                            "1"
                            span { class: "sr-only", "reaction from you" }
                        }
                    }
                }
                ContextMenuContent { label: "Message actions",
                    ContextMenuItem { onclick: move |_| on_react.call(Reaction::Like),
                        ThumbsUpIcon {}
                        "Like"
                    }
                    ContextMenuItem { onclick: move |_| on_react.call(Reaction::Love),
                        HeartIcon {}
                        "Love"
                    }
                    ContextMenuSeparator {}
                    ContextMenuItem { onclick: move |_| on_quote.call(()),
                        QuoteIcon {}
                        "Quote in reply"
                    }
                    ContextMenuItem { onclick: move |_| on_pin.call(()),
                        if message.is_pinned {
                            PinOffIcon {}
                        } else {
                            PinIcon {}
                        }
                        "{pin_label}"
                    }
                    if is_mine {
                        ContextMenuSeparator {}
                        ContextMenuItem {
                            variant: ContextMenuItemVariant::Destructive,
                            onclick: move |_| on_delete.call(()),
                            Trash2Icon {}
                            "Delete for everyone"
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn ContextMenu03() -> Element {
    let mut messages = use_signal(first_messages);
    let mut quote = use_signal(|| None::<String>);
    let mut draft = use_signal(String::new);
    let mut update = move |id: u32, change: fn(&mut Message)| {
        let mut listed = messages.write();
        let found = listed.iter_mut().find(|message| message.id == id);
        if let Some(message) = found {
            change(message);
        }
    };
    let mut react = move |id: u32, reaction: Reaction| {
        let mut listed = messages.write();
        let found = listed.iter_mut().find(|message| message.id == id);
        if let Some(message) = found {
            message.reaction = toggled_of(message.reaction, reaction);
        }
    };
    let send = move |event: FormEvent| {
        event.prevent_default();
        let text = draft.read().trim().to_string();
        if text.is_empty() {
            return;
        }
        let id = next_id_of(&messages.read());
        let mut message = message_of(id, ME, &text);
        message.quote = quote.cloned();
        messages.write().push(message);
        draft.set(String::new());
        quote.set(None);
    };
    let is_blank = draft.read().trim().is_empty();
    rsx! {
        section { aria_label: "Conversation", class: CARD,
            ul { class: "flex flex-col gap-3",
                for message in messages.cloned() {
                    MessageRow {
                        key: "{message.id}",
                        on_react: move |reaction: Reaction| react(message.id, reaction),
                        on_quote: {
                            let text = message.text.clone();
                            move |_: ()| quote.set(Some(text.clone()))
                        },
                        on_pin: move |_| update(message.id, |message| message.is_pinned = !message.is_pinned),
                        on_delete: move |_| messages.write().retain(|listed| listed.id != message.id),
                        message: message.clone(),
                    }
                }
            }
            form { class: "flex flex-col gap-2", onsubmit: send,
                if let Some(text) = quote() {
                    div { class: "bg-foreground/[0.04] flex items-center gap-2 rounded-md py-1 ps-2.5 pe-1 transition-opacity duration-150 starting:opacity-0",
                        p { class: "text-muted-foreground min-w-0 flex-1 truncate text-xs", "{text}" }
                        Button {
                            r#type: "button",
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::IconSm,
                            aria_label: "Remove the quote",
                            onclick: move |_| quote.set(None),
                            XIcon {}
                        }
                    }
                }
                div { class: "flex gap-2",
                    Input {
                        class: "flex-1",
                        aria_label: "Reply",
                        placeholder: "Write a reply",
                        value: draft(),
                        on_value_change: move |next: String| draft.set(next),
                    }
                    Button { r#type: "submit", disabled: is_blank, "Send reply" }
                }
            }
        }
    }
}

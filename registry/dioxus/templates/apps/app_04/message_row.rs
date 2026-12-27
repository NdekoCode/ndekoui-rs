use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{IconProps, MessageSquareIcon, SmileIcon, TrashIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant, button_variants};
use crate::components::ui::dropdown_menu::{
    DropdownMenu, DropdownMenuContent, DropdownMenuItem, DropdownMenuTrigger,
};

use super::composer::{ROOM_FIELD, THREAD_FIELD};
use super::data::{ME, PEOPLE};
use super::dom::focus_later;
use super::model::{Body, Message, REACTIONS, Reaction, names_of, reaction_name_of, words_of};
use super::parts::{Face, reaction_icon_of};
use super::store::{Store, act};
use super::voice_bubble::VoiceBubble;

const ROW: &str = "group/message relative flex gap-3 rounded-lg px-3 transition-colors duration-200 hover:bg-foreground/[0.025]";

const TOOLS: &str = "bg-popover hairline-ring ring-border absolute -top-3 right-3 z-10 flex rounded-full p-0.5 opacity-0 shadow-[0_2px_8px_-2px_rgb(0_0_0/0.16)] transition-opacity duration-150 group-focus-within/message:opacity-100 group-hover/message:opacity-100 has-aria-expanded:opacity-100 pointer-coarse:opacity-100";

const REACTION: &str = "inline-flex h-6 cursor-pointer items-center gap-1 rounded-full px-2 text-xs tabular-nums outline-none transition-[background-color,scale,opacity] duration-150 active:scale-[0.97] focus-visible:ring-[3px] focus-visible:ring-ring/25 starting:opacity-0 [&>svg]:size-3.5";

fn reaction_tone_of(is_mine: bool) -> &'static str {
    if is_mine {
        return "bg-primary/10 text-primary-ink";
    }
    "bg-foreground/[0.05] text-muted-foreground hover:bg-foreground/[0.08]"
}

fn open_thread(store: Store, id: u32) {
    act(store, |chat| chat.open_thread(id));
    focus_later("[data-sheet-close=\"thread\"]");
}

fn delete_message(store: Store, id: u32, is_in_room: bool) {
    act(store, |chat| chat.delete(id));
    if is_in_room {
        focus_later(ROOM_FIELD);
        return;
    }
    focus_later(THREAD_FIELD);
}

fn row_tone_of(is_found: bool, is_grouped: bool) -> &'static str {
    match (is_found, is_grouped) {
        (true, _) => "bg-primary/10 hover:bg-primary/10 py-2",
        (false, true) => "py-0.5 pointer-coarse:mt-2 pointer-coarse:pt-6",
        (false, false) => "mt-2 py-1.5",
    }
}

#[component]
fn Tools(store: Store, id: u32, is_mine: bool, has_thread: bool) -> Element {
    let trigger = button_variants(ButtonVariant::Ghost, ButtonSize::IconSm);
    rsx! {
        div { role: "group", aria_label: "Message actions", class: TOOLS,
            DropdownMenu {
                DropdownMenuTrigger {
                    class: cn(&[&trigger, "size-7 rounded-full"]),
                    aria_label: "Add a reaction",
                    SmileIcon {}
                }
                DropdownMenuContent { class: "w-36",
                    for reaction in REACTIONS {
                        DropdownMenuItem {
                            key: "{reaction_name_of(reaction)}",
                            onclick: move |_| act(store, |chat| chat.react(id, reaction)),
                            {(reaction_icon_of(reaction))(IconProps::default())}
                            {reaction_name_of(reaction)}
                        }
                    }
                }
            }
            if has_thread {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    class: "size-7 rounded-full",
                    aria_label: "Reply in a thread",
                    onclick: move |_| open_thread(store, id),
                    MessageSquareIcon {}
                }
            }
            if is_mine {
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    class: "size-7 rounded-full",
                    aria_label: "Delete my message",
                    onclick: move |_| delete_message(store, id, has_thread),
                    TrashIcon {}
                }
            }
        }
    }
}

#[component]
fn Reactions(store: Store, id: u32, reactions: Vec<(Reaction, Vec<usize>)>) -> Element {
    rsx! {
        div { class: "flex flex-wrap gap-1 pt-1.5",
            for (reaction, people) in reactions {
                button {
                    key: "{reaction_name_of(reaction)}",
                    r#type: "button",
                    "aria-pressed": "{people.contains(&ME)}",
                    aria_label: "{reaction_name_of(reaction)}, {names_of(&people)}",
                    title: names_of(&people),
                    class: cn(&[REACTION, reaction_tone_of(people.contains(&ME))]),
                    onclick: move |_| act(store, |chat| chat.react(id, reaction)),
                    {(reaction_icon_of(reaction))(IconProps::default())}
                    "{people.len()}"
                }
            }
        }
    }
}

#[component]
fn Words(text: String) -> Element {
    rsx! {
        p { class: "text-[15px] leading-6 break-words whitespace-pre-wrap text-pretty",
            for (index, (is_mention, part)) in words_of(&text).into_iter().enumerate() {
                if is_mention {
                    span { key: "{index}", class: "bg-primary/10 text-primary-ink rounded-sm px-0.5 font-medium", "{part}" }
                } else {
                    span { key: "{index}", "{part}" }
                }
            }
        }
    }
}

#[component]
pub fn MessageRow(
    store: Store,
    message: Message,
    is_grouped: bool,
    #[props(default)] has_thread: bool,
) -> Element {
    let id = message.id;
    let author = message.author;
    let is_found = store.read().found == Some(id);
    let replies = store.read().replies_to(id).len();
    let shows_replies = has_thread && replies > 0;
    rsx! {
        li {
            "data-message": "{id}",
            class: cn(&[ROW, row_tone_of(is_found, is_grouped)]),
            if is_grouped {
                span { class: "w-8 shrink-0" }
            } else {
                Face { store, person: author, class: "size-8" }
            }
            div { class: "min-w-0 flex-1",
                if !is_grouped {
                    p { class: "flex items-baseline gap-2",
                        span { class: "truncate text-[13px] font-semibold", {PEOPLE[author].name} }
                        span { class: "text-muted-foreground shrink-0 text-xs tabular-nums", "{message.time}" }
                    }
                }
                match message.body {
                    Body::Text(text) => rsx! {
                        Words { text }
                    },
                    Body::Voice(_) => rsx! {
                        VoiceBubble { store, id }
                    },
                }
                if !message.reactions.is_empty() {
                    Reactions { store, id, reactions: message.reactions }
                }
                if shows_replies {
                    button {
                        r#type: "button",
                        class: "text-primary-ink focus-visible:ring-ring/25 mt-1 inline-flex h-6 cursor-pointer items-center gap-1.5 rounded-md text-xs font-medium underline-offset-4 outline-none hover:underline focus-visible:ring-[3px]",
                        onclick: move |_| open_thread(store, id),
                        MessageSquareIcon { class: "size-3.5" }
                        {count_of(replies, "reply", Some("replies"))}
                    }
                }
            }
            Tools { store, id, is_mine: author == ME, has_thread }
        }
    }
}

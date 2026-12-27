use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ExternalLinkIcon, LinkIcon, UnlinkIcon};
use ndekoui_dioxus::{cn, use_id};

use crate::components::recipes::MENU_ITEM;
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::copy_button::CopyButton;
use crate::components::input::Input;
use crate::components::kbd::Kbd;
use crate::components::popover::{OpenChangeReason, Popover, PopoverContent, PopoverTrigger};

use self::parts::blocks::{byte_index_of, units_of};
use self::parts::field::{select_range, with_selection};
use self::parts::surface::{CARD, LAYER};

const MENTION: &str = "bg-primary/10 text-primary-ink hover:bg-primary/15 focus-visible:ring-ring/30 inline cursor-pointer rounded-[4px] px-1 font-medium outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const LINK: &str = "text-primary-ink decoration-primary/30 hover:decoration-primary focus-visible:ring-ring/30 inline cursor-pointer rounded-[3px] text-start underline underline-offset-4 outline-none transition-colors duration-150 focus-visible:ring-[3px]";

const FIELD: &str = "field-sizing-content block max-h-40 min-h-10 w-full resize-none bg-transparent px-3 py-2.5 text-base leading-6 outline-none placeholder:text-muted-foreground md:text-sm";

struct Person {
    name: &'static str,
    role: &'static str,
    status: &'static str,
}

static PEOPLE: [Person; 5] = [
    Person {
        name: "Ilan Brandt",
        role: "Workshops",
        status: "Away until Monday",
    },
    Person {
        name: "Mira Solberg",
        role: "Coordination",
        status: "Available",
    },
    Person {
        name: "Noor Haddad",
        role: "Research",
        status: "In a call",
    },
    Person {
        name: "Oskar Lindqvist",
        role: "Print and signs",
        status: "Available",
    },
    Person {
        name: "Tomasa Reyes",
        role: "Kitchen",
        status: "Available",
    },
];

#[derive(Clone, Debug, PartialEq)]
enum Piece {
    Text(String),
    Mention(usize),
    Link { label: String, address: String },
}

fn text_piece(text: &str) -> Piece {
    Piece::Text(text.to_string())
}

fn first_pieces() -> Vec<Piece> {
    vec![
        text_piece("The signs are ready to print. "),
        Piece::Mention(3),
        text_piece(" kept the colors of last year, the file is in the "),
        Piece::Link {
            label: "shared folder".to_string(),
            address: "files.example/signs-2027".to_string(),
        },
        text_piece(". "),
        Piece::Mention(2),
        text_piece(" will read the French version before Friday."),
    ]
}

fn is_address(word: &str) -> bool {
    let is_complete = word.starts_with("https://") || word.starts_with("http://");
    is_complete && word.len() > "https://".len()
}

fn bare_address_of(address: &str) -> String {
    let trimmed = address.trim();
    let without_secure = trimmed.trim_start_matches("https://");
    without_secure.trim_start_matches("http://").to_string()
}

fn person_at_start(text: &str) -> Option<(usize, &str)> {
    let rest = text.strip_prefix('@')?;
    PEOPLE.iter().enumerate().find_map(|(index, person)| {
        let rest = rest.strip_prefix(person.name)?;
        Some((index, rest))
    })
}

fn pieces_of(text: &str) -> Vec<Piece> {
    let mut pieces = Vec::new();
    let mut plain = String::new();
    let mut rest = text;
    while let Some(letter) = rest.chars().next() {
        if let Some((person, after)) = person_at_start(rest) {
            pieces.push(text_piece(&plain));
            pieces.push(Piece::Mention(person));
            plain.clear();
            rest = after;
            continue;
        }
        let word = rest.split_whitespace().next().unwrap_or_default();
        let is_link = is_address(word) && rest.starts_with(word);
        if is_link {
            let address = bare_address_of(word);
            pieces.push(text_piece(&plain));
            pieces.push(Piece::Link {
                label: address.clone(),
                address,
            });
            plain.clear();
            rest = &rest[word.len()..];
            continue;
        }
        plain.push(letter);
        rest = &rest[letter.len_utf8()..];
    }
    pieces.push(text_piece(&plain));
    pieces.retain(|piece| *piece != Piece::Text(String::new()));
    pieces
}

fn unlinked(piece: &Piece) -> Piece {
    match piece {
        Piece::Link { label, .. } => text_piece(label),
        other => other.clone(),
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Query {
    start: usize,
    text: String,
}

fn query_before(text: &str, caret: usize) -> Option<Query> {
    let before = &text[..byte_index_of(text, caret)];
    let at = before.rfind('@')?;
    let previous = before[..at].chars().next_back();
    let starts_word = previous.is_none_or(char::is_whitespace);
    let query = &before[at + 1..];
    let is_short = !query.contains(char::is_whitespace);
    let is_query = starts_word && is_short;
    is_query.then(|| Query {
        start: units_of(&before[..at]),
        text: query.to_lowercase(),
    })
}

fn matches_of(query: Option<&Query>) -> Vec<usize> {
    let Some(query) = query else {
        return Vec::new();
    };
    let people = PEOPLE.iter().enumerate();
    let found = people.filter(|(_, person)| person.name.to_lowercase().contains(&query.text));
    found.map(|(index, _)| index).collect()
}

fn with_mention(text: &str, query: &Query, caret: usize, person: usize) -> (String, usize) {
    let from = byte_index_of(text, query.start);
    let to = byte_index_of(text, caret);
    let mention = ["@", PEOPLE[person].name, " "].concat();
    let next = [&text[..from], mention.as_str(), &text[to..]].concat();
    (next, query.start + units_of(&mention))
}

fn stepped(index: usize, count: usize, is_down: bool) -> usize {
    let most = count.max(1);
    match is_down {
        true => (index + 1) % most,
        false => (index + most - 1) % most,
    }
}

#[component]
fn MentionPiece(person: usize) -> Element {
    let person = &PEOPLE[person];
    rsx! {
        Popover {
            PopoverTrigger { class: MENTION, "@{person.name}" }
            PopoverContent { class: "flex w-60 items-center gap-3 p-3",
                Avatar { seed: person.name, class: "size-10" }
                div { class: "flex min-w-0 flex-col",
                    span { class: "truncate text-sm font-medium", {person.name} }
                    span { class: "text-muted-foreground truncate text-xs", {person.role} }
                    span { class: "text-muted-foreground truncate text-xs", {person.status} }
                }
            }
        }
    }
}

#[component]
fn LinkPiece(label: String, address: String, on_change: EventHandler<Piece>) -> Element {
    let mut draft_label = use_signal(|| label.clone());
    let mut draft_address = use_signal(|| address.clone());
    let mut is_open = use_signal(|| false);
    let is_incomplete = draft_label.read().trim().is_empty() || !draft_address.read().contains('.');
    let current = Piece::Link {
        label: label.clone(),
        address: address.clone(),
    };
    let full_address = format!("https://{address}");
    let reset_label = label.clone();
    let reset_address = address.clone();
    let save = move |event: FormEvent| {
        event.prevent_default();
        let next = Piece::Link {
            label: draft_label.peek().trim().to_string(),
            address: bare_address_of(&draft_address.peek()),
        };
        is_open.set(false);
        on_change.call(next);
    };
    rsx! {
        Popover {
            open: is_open(),
            on_open_change: move |(next, _): (bool, OpenChangeReason)| {
                draft_label.set(reset_label.clone());
                draft_address.set(reset_address.clone());
                is_open.set(next);
            },
            PopoverTrigger { class: LINK, "{label}" }
            PopoverContent { class: "flex w-72 flex-col gap-3 p-3",
                div { class: "flex items-center gap-1.5",
                    LinkIcon { class: "text-muted-foreground size-3.5 shrink-0" }
                    span { class: "min-w-0 flex-1 truncate text-xs", "{address}" }
                    CopyButton { text: full_address.clone(), label: "Copy the address" }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::IconSm,
                        class: "text-muted-foreground size-6",
                        aria_label: "Remove the link",
                        onclick: move |_| on_change.call(unlinked(&current)),
                        UnlinkIcon { class: "size-3.5" }
                    }
                }
                form { onsubmit: save, class: "flex flex-col gap-2",
                    Input {
                        aria_label: "Text of the link",
                        value: draft_label(),
                        on_value_change: move |next: String| draft_label.set(next),
                    }
                    Input {
                        aria_label: "Address",
                        value: draft_address(),
                        on_value_change: move |next: String| draft_address.set(next),
                    }
                    Button { r#type: "submit", size: ButtonSize::Sm, disabled: is_incomplete, "Save the link" }
                }
            }
        }
    }
}

#[component]
pub fn Editor07() -> Element {
    let mut paragraphs = use_signal(|| vec![first_pieces()]);
    let mut draft = use_signal(String::new);
    let mut caret = use_signal(|| 0_usize);
    let mut index = use_signal(|| 0_usize);
    let mut is_dismissed = use_signal(|| false);
    let field_id = use_id();
    let list_id = format!("{field_id}-people");
    let read_id = use_signal(|| field_id.clone());
    let query = query_before(&draft.read(), caret());
    let is_searching = query.is_some() && !is_dismissed();
    let people = matches_of(query.as_ref());
    let current = index().min(people.len().saturating_sub(1));
    let is_listed = is_searching && !people.is_empty();
    let cannot_add = draft.read().trim().is_empty();
    let read_caret = move || {
        with_selection(&read_id.peek(), move |start, _end| {
            let mut caret = caret;
            caret.set(start);
        });
    };
    let mut pick = move |person: usize| {
        let text = draft.peek().clone();
        let Some(query) = query_before(&text, *caret.peek()) else {
            return;
        };
        let (next, next_caret) = with_mention(&text, &query, *caret.peek(), person);
        draft.set(next);
        caret.set(next_caret);
        index.set(0);
        select_range(&read_id.peek(), next_caret, next_caret);
    };
    let mut add = move || {
        let text = draft.take();
        caret.set(0);
        if text.trim().is_empty() {
            return;
        }
        paragraphs.write().push(pieces_of(text.trim()));
    };
    let shown_people = people.clone();
    let press_key = move |event: KeyboardEvent| {
        let key = event.key();
        let is_send = key == Key::Enter && !event.modifiers().shift();
        if !is_listed {
            if is_send {
                event.prevent_default();
                add();
            }
            return;
        }
        match key {
            Key::ArrowDown => index.set(stepped(current, shown_people.len(), true)),
            Key::ArrowUp => index.set(stepped(current, shown_people.len(), false)),
            Key::Escape => is_dismissed.set(true),
            Key::Enter | Key::Tab => pick(shown_people[current]),
            _ => return,
        }
        event.prevent_default();
    };
    rsx! {
        section { aria_label: "Mentions and links", class: cn(&[CARD, "flex w-full max-w-lg flex-col gap-5 p-5"]),
            div { class: "flex flex-col gap-3",
                for (row, pieces) in paragraphs().into_iter().enumerate() {
                    p { key: "{row}", class: "text-sm leading-7 break-words",
                        for (position, piece) in pieces.into_iter().enumerate() {
                            match piece {
                                Piece::Text(text) => rsx! {
                                    span { key: "{position}", "{text}" }
                                },
                                Piece::Mention(person) => rsx! {
                                    MentionPiece { key: "{position}", person }
                                },
                                Piece::Link { label, address } => rsx! {
                                    LinkPiece {
                                        key: "{position}",
                                        label,
                                        address,
                                        on_change: move |next: Piece| paragraphs.write()[row][position] = next,
                                    }
                                },
                            }
                        }
                    }
                }
            }
            form {
                class: "bg-card hairline-ring ring-foreground/12 focus-within:ring-ring/25 relative flex flex-col rounded-lg transition-shadow duration-150 focus-within:ring-[3px]",
                onsubmit: move |event| {
                    event.prevent_default();
                    add();
                },
                if is_searching {
                    div { class: cn(&[LAYER, "bottom-full left-0 mb-2 w-64 max-w-full origin-bottom-left"]),
                        if people.is_empty() {
                            p { class: "text-muted-foreground px-2 py-2.5 text-[13px]", "Nobody has this name." }
                        }
                        div { id: list_id.clone(), role: "listbox", aria_label: "People",
                            for (position, person) in people.iter().copied().enumerate() {
                                div {
                                    key: "{person}",
                                    role: "option",
                                    aria_selected: "{position == current}",
                                    class: MENU_ITEM,
                                    "data-highlighted": (position == current).then_some("true"),
                                    onmouseenter: move |_| index.set(position),
                                    onmousedown: move |event| {
                                        event.prevent_default();
                                        pick(person);
                                    },
                                    Avatar { seed: PEOPLE[person].name, class: "size-5" }
                                    span { class: "min-w-0 flex-1 truncate", {PEOPLE[person].name} }
                                    span { class: "text-muted-foreground truncate text-xs", {PEOPLE[person].role} }
                                }
                            }
                        }
                    }
                }
                textarea {
                    id: field_id,
                    class: FIELD,
                    rows: "1",
                    role: "combobox",
                    aria_label: "Add a paragraph",
                    aria_expanded: "{is_listed}",
                    aria_controls: list_id,
                    placeholder: "Write, mention with @, or paste an address",
                    value: draft(),
                    oninput: move |event| {
                        draft.set(event.value());
                        is_dismissed.set(false);
                        read_caret();
                    },
                    onclick: move |_| read_caret(),
                    onkeyup: move |_| read_caret(),
                    onkeydown: press_key,
                }
                div { class: "flex items-center gap-1.5 p-2 pl-3",
                    span { class: "text-muted-foreground flex items-center gap-1.5 text-xs max-sm:hidden",
                        Kbd { "@" }
                        "mentions someone,"
                        ExternalLinkIcon { class: "size-3.5" }
                        "an address becomes a link"
                    }
                    Button { r#type: "submit", size: ButtonSize::Sm, class: "ml-auto", disabled: cannot_add, "Add" }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

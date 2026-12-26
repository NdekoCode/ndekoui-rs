use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ExternalLinkIcon, LinkIcon, UnlinkIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::recipes::MENU_ITEM;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::input::Input;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::popover::{OpenChangeReason, Popover, PopoverContent, PopoverTrigger};

use super::parts::blocks::{byte_index_of, units_of};
use super::parts::field::{select_range, with_selection};
use super::parts::surface::{CARD, LAYER};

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
fn MentionPiece(person: usize) -> impl IntoView {
    let person = &PEOPLE[person];
    view! {
        <Popover>
            <PopoverTrigger class=MENTION>"@" {person.name}</PopoverTrigger>
            <PopoverContent class="flex w-60 items-center gap-3 p-3">
                <Avatar seed=person.name class="size-10" />
                <div class="flex min-w-0 flex-col">
                    <span class="truncate text-sm font-medium">{person.name}</span>
                    <span class="text-muted-foreground truncate text-xs">{person.role}</span>
                    <span class="text-muted-foreground truncate text-xs">{person.status}</span>
                </div>
            </PopoverContent>
        </Popover>
    }
}

#[component]
fn LinkPiece(label: String, address: String, on_change: Callback<Piece>) -> impl IntoView {
    let draft_label = RwSignal::new(label.clone());
    let draft_address = RwSignal::new(address.clone());
    let is_open = RwSignal::new(false);
    let is_incomplete = Signal::derive(move || {
        let has_label = draft_label.with(|label| !label.trim().is_empty());
        let has_address = draft_address.with(|address| address.contains('.'));
        let is_complete = has_label && has_address;
        !is_complete
    });
    let label = StoredValue::new(label);
    let address = StoredValue::new(address);
    let full_address = move || format!("https://{}", address.get_value());
    let save = move |event: ev::SubmitEvent| {
        event.prevent_default();
        let next = Piece::Link {
            label: draft_label.get_untracked().trim().to_string(),
            address: bare_address_of(&draft_address.get_untracked()),
        };
        is_open.set(false);
        on_change.run(next);
    };
    let unlink = move |_: ev::MouseEvent| {
        let current = Piece::Link {
            label: label.get_value(),
            address: address.get_value(),
        };
        on_change.run(unlinked(&current));
    };
    let change_open = move |(next, _): (bool, OpenChangeReason)| {
        draft_label.set(label.get_value());
        draft_address.set(address.get_value());
        is_open.set(next);
    };
    view! {
        <Popover open=is_open on_open_change=Callback::new(change_open)>
            <PopoverTrigger class=LINK>{label.get_value()}</PopoverTrigger>
            <PopoverContent class="flex w-72 flex-col gap-3 p-3">
                <div class="flex items-center gap-1.5">
                    <LinkIcon class="text-muted-foreground size-3.5 shrink-0" />
                    <span class="min-w-0 flex-1 truncate text-xs">{address.get_value()}</span>
                    <CopyButton text=full_address() label="Copy the address" />
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        class="text-muted-foreground size-6"
                        attr:aria-label="Remove the link"
                        on_click=unlink
                    >
                        <UnlinkIcon class="size-3.5" />
                    </Button>
                </div>
                <form on:submit=save class="flex flex-col gap-2">
                    <Input
                        attr:aria-label="Text of the link"
                        value=draft_label
                        on_value_change=move |next: String| draft_label.set(next)
                    />
                    <Input
                        attr:aria-label="Address"
                        value=draft_address
                        on_value_change=move |next: String| draft_address.set(next)
                    />
                    <Button r#type="submit" size=ButtonSize::Sm disabled=is_incomplete>
                        "Save the link"
                    </Button>
                </form>
            </PopoverContent>
        </Popover>
    }
}

#[component]
pub fn Editor07() -> impl IntoView {
    let paragraphs = RwSignal::new(vec![first_pieces()]);
    let draft = RwSignal::new(String::new());
    let caret = RwSignal::new(0_usize);
    let index = RwSignal::new(0_usize);
    let is_dismissed = RwSignal::new(false);
    let field_id = StoredValue::new(use_id());
    let list_id = StoredValue::new(format!("{}-people", field_id.get_value()));
    let query = Memo::new(move |_| draft.with(|draft| query_before(draft, caret.get())));
    let is_searching = move || query.with(Option::is_some) && !is_dismissed.get();
    let people = Memo::new(move |_| query.with(|query| matches_of(query.as_ref())));
    let current = Memo::new(move |_| {
        let last = people.with(Vec::len).saturating_sub(1);
        index.get().min(last)
    });
    let is_listed = Memo::new(move |_| {
        let has_people = people.with(|people| !people.is_empty());
        has_people && is_searching()
    });
    let cannot_add = Signal::derive(move || draft.with(|draft| draft.trim().is_empty()));
    let read_caret = move || {
        with_selection(&field_id.get_value(), move |start, _end| caret.set(start));
    };
    let pick = move |person: usize| {
        let text = draft.get_untracked();
        let from = caret.get_untracked();
        let Some(query) = query_before(&text, from) else {
            return;
        };
        let (next, next_caret) = with_mention(&text, &query, from, person);
        draft.set(next);
        caret.set(next_caret);
        index.set(0);
        select_range(&field_id.get_value(), next_caret, next_caret);
    };
    let add = move || {
        let text = draft.get_untracked();
        draft.set(String::new());
        caret.set(0);
        if text.trim().is_empty() {
            return;
        }
        paragraphs.update(|paragraphs| paragraphs.push(pieces_of(text.trim())));
    };
    let submit = move |event: ev::SubmitEvent| {
        event.prevent_default();
        add();
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_send = key == "Enter" && !event.shift_key();
        if !is_listed.get_untracked() {
            if is_send {
                event.prevent_default();
                add();
            }
            return;
        }
        let shown = people.get_untracked();
        let position = current.get_untracked();
        match key.as_str() {
            "ArrowDown" => index.set(stepped(position, shown.len(), true)),
            "ArrowUp" => index.set(stepped(position, shown.len(), false)),
            "Escape" => is_dismissed.set(true),
            "Enter" | "Tab" => pick(shown[position]),
            _ => return,
        }
        event.prevent_default();
    };
    let write = move |event: ev::Event| {
        draft.set(event_target_value(&event));
        is_dismissed.set(false);
        read_caret();
    };
    let person_option = move |(position, person): (usize, usize)| {
        let is_current = move || current.get() == position;
        let person_shown = &PEOPLE[person];
        let press = move |event: ev::MouseEvent| {
            event.prevent_default();
            pick(person);
        };
        view! {
            <div
                role="option"
                aria-selected=move || is_current().to_string()
                class=MENU_ITEM
                data-highlighted=move || is_current().then_some("true")
                on:mouseenter=move |_| index.set(position)
                on:mousedown=press
            >
                <Avatar seed=person_shown.name class="size-5" />
                <span class="min-w-0 flex-1 truncate">{person_shown.name}</span>
                <span class="text-muted-foreground truncate text-xs">{person_shown.role}</span>
            </div>
        }
    };
    let options = move || {
        let numbered = people.get().into_iter().enumerate();
        numbered.map(person_option).collect_view()
    };
    let piece_view = move |row: usize, position: usize, piece: Piece| match piece {
        Piece::Text(text) => view! { <span>{text}</span> }.into_any(),
        Piece::Mention(person) => view! { <MentionPiece person=person /> }.into_any(),
        Piece::Link { label, address } => {
            let change = Callback::new(move |next: Piece| {
                paragraphs.update(|paragraphs| paragraphs[row][position] = next);
            });
            view! { <LinkPiece label=label address=address on_change=change /> }.into_any()
        }
    };
    let paragraph_view = move |(row, pieces): (usize, Vec<Piece>)| {
        let numbered = pieces.into_iter().enumerate();
        let pieces = numbered
            .map(|(position, piece)| piece_view(row, position, piece))
            .collect_view();
        view! { <p class="text-sm leading-7 break-words">{pieces}</p> }
    };
    let written = move || {
        let numbered = paragraphs.get().into_iter().enumerate();
        numbered.map(paragraph_view).collect_view()
    };
    let layer_class = StoredValue::new(cn(&[
        LAYER,
        "bottom-full left-0 mb-2 w-64 max-w-full origin-bottom-left",
    ]));
    view! {
        <section
            aria-label="Mentions and links"
            class=cn(&[CARD, "flex w-full max-w-lg flex-col gap-5 p-5"])
        >
            <div class="flex flex-col gap-3">{written}</div>
            <form
                class="bg-card hairline-ring ring-foreground/12 focus-within:ring-ring/25 relative flex flex-col rounded-lg transition-shadow duration-150 focus-within:ring-[3px]"
                on:submit=submit
            >
                <Show when=is_searching>
                    <div class=layer_class.get_value()>
                        <Show when=move || people.with(Vec::is_empty)>
                            <p class="text-muted-foreground px-2 py-2.5 text-[13px]">
                                "Nobody has this name."
                            </p>
                        </Show>
                        <div id=list_id.get_value() role="listbox" aria-label="People">
                            {options}
                        </div>
                    </div>
                </Show>
                <textarea
                    id=field_id.get_value()
                    class=FIELD
                    rows="1"
                    role="combobox"
                    aria-label="Add a paragraph"
                    aria-expanded=move || is_listed.get().to_string()
                    aria-controls=list_id.get_value()
                    placeholder="Write, mention with @, or paste an address"
                    prop:value=draft
                    on:input=write
                    on:click=move |_| read_caret()
                    on:keyup=move |_| read_caret()
                    on:keydown=press_key
                ></textarea>
                <div class="flex items-center gap-1.5 p-2 pl-3">
                    <span class="text-muted-foreground flex items-center gap-1.5 text-xs max-sm:hidden">
                        <Kbd>"@"</Kbd>
                        "mentions someone,"
                        <ExternalLinkIcon class="size-3.5" />
                        "an address becomes a link"
                    </span>
                    <Button
                        r#type="submit"
                        size=ButtonSize::Sm
                        class="ml-auto"
                        disabled=cannot_add
                    >
                        "Add"
                    </Button>
                </div>
            </form>
        </section>
    }
}

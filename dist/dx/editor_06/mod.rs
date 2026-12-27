use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{CheckIcon, ChevronDownIcon, ChevronUpIcon, UndoIcon, XIcon};

use crate::components::words::count_of;
use crate::components::avatar::Avatar;
use crate::components::button::{Button, ButtonSize, ButtonVariant};

use self::parts::surface::{CARD, ENTER};

const REMOVED: &str = "text-destructive-ink decoration-destructive/60 line-through";

const ADDED: &str = "text-success-foreground decoration-success/60 underline underline-offset-4";

const SUGGESTION: &str = "focus-visible:ring-ring/30 cursor-pointer rounded-[3px] px-0.5 outline-none transition-colors duration-150 hover:bg-foreground/[0.05] focus-visible:ring-[3px] data-active:bg-primary/10";

#[derive(Clone, Copy, Debug, PartialEq)]
struct Suggestion {
    author: &'static str,
    reason: &'static str,
    removed: &'static str,
    added: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Piece {
    Text(&'static str),
    Suggested(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    Accepted,
    Refused,
}

type Verdicts = [Option<Verdict>; SUGGESTION_COUNT];

const SUGGESTION_COUNT: usize = 4;

static SUGGESTIONS: [Suggestion; SUGGESTION_COUNT] = [
    Suggestion {
        author: "Ilan Brandt",
        reason: "Say what people get first",
        removed: "It is now possible to export",
        added: "You can export",
    },
    Suggestion {
        author: "Noor Haddad",
        reason: "The button has a new name",
        removed: "Generate",
        added: "Prepare",
    },
    Suggestion {
        author: "Ilan Brandt",
        reason: "Nobody needs this sentence",
        removed: "This was a long awaited feature. ",
        added: "",
    },
    Suggestion {
        author: "Noor Haddad",
        reason: "Tell them how long it takes",
        removed: "",
        added: ", usually within a minute",
    },
];

const PIECES: [Piece; 8] = [
    Piece::Suggested(0),
    Piece::Text(
        " every table of your workspace as one archive. Open the settings, choose the tables, then press ",
    ),
    Piece::Suggested(1),
    Piece::Text(" the archive. "),
    Piece::Suggested(2),
    Piece::Text("We send the link by email"),
    Piece::Suggested(3),
    Piece::Text(". It stays valid for seven days."),
];

fn step_from(verdicts: &Verdicts, from: usize, is_forward: bool) -> Option<usize> {
    let count = verdicts.len();
    let mut offsets = 1..=count;
    let wanted = offsets.find(|offset| {
        let index = index_at(from, *offset, count, is_forward);
        verdicts[index].is_none()
    })?;
    Some(index_at(from, wanted, count, is_forward))
}

fn index_at(from: usize, offset: usize, count: usize, is_forward: bool) -> usize {
    match is_forward {
        true => (from + offset) % count,
        false => (from + count - offset) % count,
    }
}

fn open_count_of(verdicts: &Verdicts) -> usize {
    verdicts.iter().filter(|verdict| verdict.is_none()).count()
}

fn accepted_count_of(verdicts: &Verdicts) -> usize {
    let accepted = verdicts
        .iter()
        .filter(|verdict| **verdict == Some(Verdict::Accepted));
    accepted.count()
}

fn settled_text_of(suggestion: &Suggestion, verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Accepted => suggestion.added,
        Verdict::Refused => suggestion.removed,
    }
}

fn filled(verdicts: &Verdicts, verdict: Verdict) -> Verdicts {
    verdicts.map(|current| current.or(Some(verdict)))
}

fn status_of(verdicts: &Verdicts) -> String {
    let open = open_count_of(verdicts);
    if open > 0 {
        return count_of(open, "open suggestion", None);
    }
    let accepted = accepted_count_of(verdicts);
    let refused = verdicts.len() - accepted;
    format!("{accepted} accepted, {refused} refused")
}

fn change_text_of(suggestion: &Suggestion) -> &'static str {
    match (suggestion.removed.is_empty(), suggestion.added.is_empty()) {
        (true, _) => "Addition",
        (_, true) => "Removal",
        _ => "Replacement",
    }
}

#[component]
pub fn Editor06() -> Element {
    let mut verdicts = use_signal(|| [None; SUGGESTION_COUNT]);
    let mut history = use_signal(Vec::<Verdicts>::new);
    let mut active = use_signal(|| 0_usize);
    let current = verdicts();
    let is_open = open_count_of(&current) > 0;
    let shown = SUGGESTIONS[active()];
    let mut change = move |next: Verdicts| {
        let before = *verdicts.peek();
        history.write().push(before);
        verdicts.set(next);
        let following = step_from(&next, *active.peek(), true);
        if let Some(index) = following {
            active.set(index);
        }
    };
    let mut settle = move |verdict: Verdict| {
        let mut next = *verdicts.peek();
        next[*active.peek()] = Some(verdict);
        change(next);
    };
    let mut settle_all = move |verdict: Verdict| {
        let next = filled(&verdicts.peek(), verdict);
        change(next);
    };
    let mut step = move |is_forward: bool| {
        let next = step_from(&verdicts.peek(), *active.peek(), is_forward);
        if let Some(index) = next {
            active.set(index);
        }
    };
    let undo = move |_| {
        let before = history.write().pop();
        if let Some(before) = before {
            verdicts.set(before);
            let is_settled = before[*active.peek()].is_some();
            let open = step_from(&before, *active.peek(), true).filter(|_| is_settled);
            if let Some(index) = open {
                active.set(index);
            }
        }
    };
    rsx! {
        section { aria_label: "Suggested changes", class: cn(&[CARD, "w-full max-w-xl p-1.5"]),
            div { class: "flex flex-col gap-3 p-4",
                h3 { class: "text-lg font-semibold", "Exporting your workspace" }
                p { class: "text-sm leading-7",
                    for (index, piece) in PIECES.into_iter().enumerate() {
                        PieceView {
                            key: "{index}",
                            piece,
                            verdicts: current,
                            active: active(),
                            on_pick: move |picked| active.set(picked),
                        }
                    }
                }
            }
            div { class: "bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3",
                if is_open {
                    div { key: "{active()}", class: cn(&[ENTER, "flex items-start gap-2.5"]),
                        Avatar { seed: shown.author, class: "size-7" }
                        div { class: "flex min-w-0 flex-1 flex-col",
                            p { class: "truncate text-[13px] font-medium", {shown.author} }
                            p { class: "text-muted-foreground text-xs", "{change_text_of(&shown)}: {shown.reason}" }
                        }
                        div { class: "flex shrink-0",
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconSm,
                                aria_label: "Previous suggestion",
                                onclick: move |_| step(false),
                                ChevronUpIcon {}
                            }
                            Button {
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::IconSm,
                                aria_label: "Next suggestion",
                                onclick: move |_| step(true),
                                ChevronDownIcon {}
                            }
                        }
                    }
                    div { class: "flex flex-wrap gap-2",
                        Button { size: ButtonSize::Sm, onclick: move |_| settle(Verdict::Accepted),
                            CheckIcon {}
                            "Accept"
                        }
                        Button {
                            variant: ButtonVariant::Outline,
                            size: ButtonSize::Sm,
                            onclick: move |_| settle(Verdict::Refused),
                            XIcon {}
                            "Refuse"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            class: "text-muted-foreground sm:ml-auto",
                            onclick: move |_| settle_all(Verdict::Accepted),
                            "Accept all"
                        }
                        Button {
                            variant: ButtonVariant::Ghost,
                            size: ButtonSize::Sm,
                            class: "text-muted-foreground",
                            onclick: move |_| settle_all(Verdict::Refused),
                            "Refuse all"
                        }
                    }
                } else {
                    p { class: cn(&[ENTER, "text-[13px]"]), "Every suggestion has an answer. The text above is ready." }
                }
                div { class: "flex min-h-7 items-center justify-between",
                    p { role: "status", class: "text-muted-foreground text-xs tabular-nums", {status_of(&current)} }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        disabled: history.read().is_empty(),
                        onclick: undo,
                        UndoIcon {}
                        "Undo"
                    }
                }
            }
        }
    }
}

#[component]
fn PieceView(
    piece: Piece,
    verdicts: Verdicts,
    active: usize,
    on_pick: EventHandler<usize>,
) -> Element {
    let index = match piece {
        Piece::Text(text) => return rsx! { {text} },
        Piece::Suggested(index) => index,
    };
    let suggestion = SUGGESTIONS[index];
    if let Some(verdict) = verdicts[index] {
        let text = settled_text_of(&suggestion, verdict);
        return rsx! { {text} };
    }
    rsx! {
        span {
            role: "button",
            tabindex: "0",
            class: SUGGESTION,
            "data-active": (index == active).then_some("true"),
            aria_label: "{change_text_of(&suggestion)} by {suggestion.author}",
            onclick: move |_| on_pick.call(index),
            onkeydown: move |event| {
                if event.key() == Key::Enter {
                    on_pick.call(index);
                }
            },
            del { class: REMOVED, {suggestion.removed} }
            ins { class: ADDED, {suggestion.added} }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

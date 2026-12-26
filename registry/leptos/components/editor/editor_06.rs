use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{CheckIcon, ChevronDownIcon, ChevronUpIcon, UndoIcon, XIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::surface::{CARD, ENTER};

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
fn SuggestionView(
    index: usize,
    verdicts: RwSignal<Verdicts>,
    active: RwSignal<usize>,
) -> impl IntoView {
    let suggestion = &SUGGESTIONS[index];
    let verdict = Memo::new(move |_| verdicts.with(|verdicts| verdicts[index]));
    let open_view = move || {
        let press_key = move |event: ev::KeyboardEvent| {
            if event.key() == "Enter" {
                active.set(index);
            }
        };
        view! {
            <span
                role="button"
                tabindex="0"
                class=SUGGESTION
                data-active=move || (active.get() == index).then_some("true")
                aria-label=format!("{} by {}", change_text_of(suggestion), suggestion.author)
                on:click=move |_| active.set(index)
                on:keydown=press_key
            >
                <del class=REMOVED>{suggestion.removed}</del>
                <ins class=ADDED>{suggestion.added}</ins>
            </span>
        }
    };
    move || {
        let Some(verdict) = verdict.get() else {
            return open_view().into_any();
        };
        settled_text_of(suggestion, verdict).into_any()
    }
}

#[component]
pub fn Editor06() -> impl IntoView {
    let verdicts: RwSignal<Verdicts> = RwSignal::new([None; SUGGESTION_COUNT]);
    let history = RwSignal::new(Vec::<Verdicts>::new());
    let active = RwSignal::new(0_usize);
    let is_open = move || verdicts.with(open_count_of) > 0;
    let cannot_undo = Signal::derive(move || history.with(Vec::is_empty));
    let change = move |next: Verdicts| {
        let before = verdicts.get_untracked();
        history.update(|history| history.push(before));
        verdicts.set(next);
        let following = step_from(&next, active.get_untracked(), true);
        if let Some(index) = following {
            active.set(index);
        }
    };
    let settle = move |verdict: Verdict| {
        let mut next = verdicts.get_untracked();
        next[active.get_untracked()] = Some(verdict);
        change(next);
    };
    let settle_all = move |verdict: Verdict| change(filled(&verdicts.get_untracked(), verdict));
    let step = move |is_forward: bool| {
        let next = step_from(
            &verdicts.get_untracked(),
            active.get_untracked(),
            is_forward,
        );
        if let Some(index) = next {
            active.set(index);
        }
    };
    let undo = move |_: ev::MouseEvent| {
        let before = history.try_update(Vec::pop).flatten();
        if let Some(before) = before {
            verdicts.set(before);
            let current = active.get_untracked();
            let is_settled = before[current].is_some();
            let open = step_from(&before, current, true).filter(|_| is_settled);
            if let Some(index) = open {
                active.set(index);
            }
        }
    };
    let piece_view = move |piece: Piece| match piece {
        Piece::Text(text) => text.into_any(),
        Piece::Suggested(index) => {
            view! { <SuggestionView index=index verdicts=verdicts active=active /> }.into_any()
        }
    };
    let pieces = PIECES.into_iter().map(piece_view).collect_view();
    let detail = move || {
        let shown = &SUGGESTIONS[active.get()];
        view! {
            <div class=cn(&[ENTER, "flex min-w-0 flex-1 items-start gap-2.5"])>
                <Avatar seed=shown.author class="size-7" />
                <div class="flex min-w-0 flex-1 flex-col">
                    <p class="truncate text-[13px] font-medium">{shown.author}</p>
                    <p class="text-muted-foreground text-xs">
                        {change_text_of(shown)} ": " {shown.reason}
                    </p>
                </div>
            </div>
        }
    };
    view! {
        <section aria-label="Suggested changes" class=cn(&[CARD, "w-full max-w-xl p-1.5"])>
            <div class="flex flex-col gap-3 p-4">
                <h3 class="text-lg font-semibold">"Exporting your workspace"</h3>
                <p class="text-sm leading-7">{pieces}</p>
            </div>
            <div class="bg-foreground/[0.03] flex flex-col gap-3 rounded-lg p-3">
                <Show
                    when=is_open
                    fallback=|| {
                        view! {
                            <p class=cn(
                                &[ENTER, "text-[13px]"],
                            )>"Every suggestion has an answer. The text above is ready."</p>
                        }
                    }
                >
                    <div class="flex items-start gap-2.5">
                        {detail}
                        <div class="flex shrink-0">
                            <Button
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::IconSm
                                attr:aria-label="Previous suggestion"
                                on_click=move |_: ev::MouseEvent| step(false)
                            >
                                <ChevronUpIcon />
                            </Button>
                            <Button
                                variant=ButtonVariant::Ghost
                                size=ButtonSize::IconSm
                                attr:aria-label="Next suggestion"
                                on_click=move |_: ev::MouseEvent| step(true)
                            >
                                <ChevronDownIcon />
                            </Button>
                        </div>
                    </div>
                    <div class="flex flex-wrap gap-2">
                        <Button
                            size=ButtonSize::Sm
                            on_click=move |_: ev::MouseEvent| settle(Verdict::Accepted)
                        >
                            <CheckIcon />
                            "Accept"
                        </Button>
                        <Button
                            variant=ButtonVariant::Outline
                            size=ButtonSize::Sm
                            on_click=move |_: ev::MouseEvent| settle(Verdict::Refused)
                        >
                            <XIcon />
                            "Refuse"
                        </Button>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            class="text-muted-foreground sm:ml-auto"
                            on_click=move |_: ev::MouseEvent| settle_all(Verdict::Accepted)
                        >
                            "Accept all"
                        </Button>
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            class="text-muted-foreground"
                            on_click=move |_: ev::MouseEvent| settle_all(Verdict::Refused)
                        >
                            "Refuse all"
                        </Button>
                    </div>
                </Show>
                <div class="flex min-h-7 items-center justify-between">
                    <p role="status" class="text-muted-foreground text-xs tabular-nums">
                        {move || verdicts.with(status_of)}
                    </p>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::Sm
                        disabled=cannot_undo
                        on_click=undo
                    >
                        <UndoIcon />
                        "Undo"
                    </Button>
                </div>
            </div>
        </section>
    }
}

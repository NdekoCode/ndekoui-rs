use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{CheckIcon, XIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::kbd::Kbd;
use crate::components::ui::page_moves::focus_on;

use super::parts::diff::{Kind, Piece, word_pieces};
use super::parts::looks::{CARD, HEAD};

const OLD_TEXT: &str = "Our rye loaf is baked every night with flour from the mill at Windmill Yard. It keeps for three days in a paper bag. Ask at the counter if you want it sliced, we do it for free.";

const NEW_TEXT: &str = "Our rye loaf is baked every night with whole flour from the mill at Mill Bridge. It keeps for five days in a cloth bag. Ask at the counter if you want it sliced.";

const MARK: &str = "focus-visible:ring-ring/50 data-lit:ring-primary/60 cursor-pointer rounded-sm px-0.5 outline-none transition-[background-color,box-shadow] duration-150 focus-visible:ring-[3px] data-lit:ring-2";

const REMOVED: &str = "bg-destructive/15 text-destructive-ink line-through decoration-1";

const ADDED: &str = "bg-success/20 text-success-foreground no-underline";

#[derive(Clone, Copy, Debug, PartialEq)]
enum Answer {
    Waiting,
    Taken,
    Refused,
}

#[derive(Clone, Debug, PartialEq)]
struct Chunk {
    index: usize,
    same: String,
    removed: String,
    added: String,
}

impl Chunk {
    fn is_change(&self) -> bool {
        self.same.is_empty()
    }

    fn result(&self, answer: Answer) -> String {
        if !self.is_change() {
            return self.same.clone();
        }
        if answer == Answer::Taken {
            return self.added.clone();
        }
        self.removed.clone()
    }
}

fn empty_chunk(index: usize) -> Chunk {
    Chunk {
        index,
        same: String::new(),
        removed: String::new(),
        added: String::new(),
    }
}

fn needs_new_chunk(last: Option<&Chunk>, piece: &Piece) -> bool {
    let is_same = piece.kind == Kind::Same;
    last.is_none_or(|chunk| chunk.is_change() == is_same)
}

fn chunks_between(old: &str, new: &str) -> Vec<Chunk> {
    let mut chunks: Vec<Chunk> = Vec::new();
    let pieces = joined_spaces(word_pieces(old, new));
    for piece in pieces {
        if needs_new_chunk(chunks.last(), &piece) {
            chunks.push(empty_chunk(chunks.len()));
        }
        let Some(chunk) = chunks.last_mut() else {
            continue;
        };
        match piece.kind {
            Kind::Same => chunk.same.push_str(&piece.text),
            Kind::Removed => chunk.removed.push_str(&piece.text),
            Kind::Added => chunk.added.push_str(&piece.text),
        }
    }
    chunks
}

fn joined_spaces(pieces: Vec<Piece>) -> Vec<Piece> {
    let mut joined = Vec::new();
    for (index, piece) in pieces.iter().enumerate() {
        let is_space = piece.kind == Kind::Same && piece.text.trim().is_empty();
        let is_change_at = |place: Option<usize>| {
            let near = place.and_then(|place| pieces.get(place));
            near.is_some_and(|near| near.kind != Kind::Same)
        };
        let is_between = is_change_at(index.checked_sub(1)) && is_change_at(Some(index + 1));
        if !(is_space && is_between) {
            joined.push(piece.clone());
            continue;
        }
        for kind in [Kind::Removed, Kind::Added] {
            joined.push(Piece {
                kind,
                text: piece.text.clone(),
            });
        }
    }
    joined
}

#[derive(Clone, Debug, PartialEq)]
struct Review {
    chunks: Vec<Chunk>,
    answers: Vec<Answer>,
    lit: Option<usize>,
}

impl Review {
    fn new() -> Self {
        let chunks = chunks_between(OLD_TEXT, NEW_TEXT);
        let answers = vec![Answer::Waiting; chunks.len()];
        let mut review = Self {
            chunks,
            answers,
            lit: None,
        };
        review.lit = review.next_waiting();
        review
    }

    fn changes(&self) -> Vec<usize> {
        let changes = self.chunks.iter().filter(|chunk| chunk.is_change());
        changes.map(|chunk| chunk.index).collect()
    }

    fn next_waiting(&self) -> Option<usize> {
        let mut changes = self.changes().into_iter();
        changes.find(|index| self.answers[*index] == Answer::Waiting)
    }

    fn waiting_count(&self) -> usize {
        let changes = self.changes().into_iter();
        changes
            .filter(|index| self.answers[*index] == Answer::Waiting)
            .count()
    }

    fn answer(&mut self, answer: Answer) {
        if let Some(lit) = self.lit {
            self.answers[lit] = answer;
        }
        self.lit = self.next_waiting();
    }

    fn answer_all(&mut self, answer: Answer) {
        for index in self.changes() {
            if self.answers[index] == Answer::Waiting {
                self.answers[index] = answer;
            }
        }
        self.lit = None;
    }

    fn reopen(&mut self, index: usize) {
        self.answers[index] = Answer::Waiting;
        self.lit = Some(index);
    }

    fn is_waiting(&self, index: usize) -> bool {
        self.answers[index] == Answer::Waiting
    }

    fn text_of(&self, index: usize) -> String {
        self.chunks[index].result(self.answers[index])
    }

    fn result(&self) -> String {
        let indexes = 0..self.chunks.len();
        indexes.map(|index| self.text_of(index)).collect()
    }

    fn press(&mut self, key: &str) -> bool {
        match key {
            "y" | "Y" => self.answer(Answer::Taken),
            "n" | "N" => self.answer(Answer::Refused),
            _ => return false,
        }
        true
    }
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

fn left_text_of(count: usize) -> String {
    match count {
        0 => "Every change has an answer".to_string(),
        count => format!("{} to answer", count_of(count, "change", None)),
    }
}

fn change_label_of(chunk: &Chunk) -> String {
    let removed = chunk.removed.trim();
    let added = chunk.added.trim();
    if added.is_empty() {
        return format!("Remove: {removed}");
    }
    if removed.is_empty() {
        return format!("Add: {added}");
    }
    format!("Replace {removed} with {added}")
}

fn mark_id_of(base: &str, index: usize) -> String {
    format!("{base}-{index}")
}

fn start_id_of(base: &str) -> String {
    format!("{base}-start")
}

fn settle_focus(base: &str, lit: Option<usize>) {
    match lit {
        Some(index) => focus_on(&mark_id_of(base, index)),
        None => focus_on(&start_id_of(base)),
    }
}

#[component]
fn ChunkView(index: usize, base: RwSignal<String>, review: RwSignal<Review>) -> impl IntoView {
    let chunk = review.read_untracked().chunks[index].clone();
    let is_change = chunk.is_change();
    let label = RwSignal::new(change_label_of(&chunk));
    let removed = RwSignal::new(chunk.removed.clone());
    let added = RwSignal::new(chunk.added.clone());
    let reopen = move || {
        review.write().reopen(index);
        settle_focus(&base.read_untracked(), Some(index));
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let key = event.key();
        let is_press = key == "Enter" || key == " ";
        if is_press {
            event.prevent_default();
            reopen();
        }
    };
    view! {
        <span>
            <Show when=move || !is_change>
                <span>{move || review.read().text_of(index)}</span>
            </Show>
            <Show when=move || is_change && review.read().is_waiting(index)>
                <span
                    id=mark_id_of(&base.read_untracked(), index)
                    role="button"
                    tabindex="0"
                    aria-label=label.read_untracked().clone()
                    data-lit=move || present_if(review.read().lit == Some(index))
                    class=MARK
                    on:click=move |_| review.write().lit = Some(index)
                    on:focus=move |_| review.write().lit = Some(index)
                >
                    <del class=REMOVED>{removed.read_untracked().clone()}</del>
                    <ins class=ADDED>{added.read_untracked().clone()}</ins>
                </span>
            </Show>
            <Show when=move || is_change && !review.read().is_waiting(index)>
                <span
                    role="button"
                    tabindex="0"
                    title="Look at this change again"
                    class="hover:bg-foreground/5 focus-visible:ring-ring/50 decoration-foreground/30 cursor-pointer rounded-sm underline decoration-dotted underline-offset-4 outline-none focus-visible:ring-[3px]"
                    on:click=move |_| reopen()
                    on:keydown=press_key
                >
                    {move || review.read().text_of(index)}
                </span>
            </Show>
        </span>
    }
}

#[component]
pub fn DiffViewer03() -> impl IntoView {
    let review = RwSignal::new(Review::new());
    let count = review.read_untracked().chunks.len();
    let id = use_id();
    let base = RwSignal::new(id);
    let answer = move |answer: Answer| {
        review.write().answer(answer);
        settle_focus(&base.read_untracked(), review.read_untracked().lit);
    };
    let accept_rest = move |_: ev::MouseEvent| {
        review.write().answer_all(Answer::Taken);
        settle_focus(&base.read_untracked(), None);
    };
    let start_again = move |_: ev::MouseEvent| {
        review.set(Review::new());
        settle_focus(&base.read_untracked(), review.read_untracked().lit);
    };
    let press_key = move |event: ev::KeyboardEvent| {
        let has_modifier = event.meta_key() || event.ctrl_key();
        if has_modifier {
            return;
        }
        let is_handled = review.write().press(&event.key());
        if is_handled {
            event.prevent_default();
            settle_focus(&base.read_untracked(), review.read_untracked().lit);
        }
    };
    view! {
        <section aria-label="Suggested wording" class=cn(&[CARD, "max-w-xl"]) on:keydown=press_key>
            <header class=HEAD>
                <h3 class="text-sm font-medium">"Rye loaf, shop page"</h3>
                <p role="status" class="text-muted-foreground text-xs tabular-nums">
                    {move || left_text_of(review.read().waiting_count())}
                </p>
                <CopyButton
                    class="ml-auto"
                    text=Signal::derive(move || review.read().result())
                    label="Copy the text as it stands"
                />
            </header>
            <p class="p-5 text-base leading-8 text-pretty">
                <For each=move || 0..count key=|index| *index let:index>
                    <ChunkView index=index base=base review=review />
                </For>
            </p>
            <footer
                class="hairline-t border-border flex min-h-14 flex-wrap items-center gap-2 px-4 py-2.5"
            >
                <Show when=move || review.read().lit.is_some()>
                    <Button
                        size=ButtonSize::Sm
                        on_click=move |_: ev::MouseEvent| answer(Answer::Taken)
                    >
                        <CheckIcon />
                        "Accept"
                        <Kbd class="ml-1">"Y"</Kbd>
                    </Button>
                    <Button
                        variant=ButtonVariant::Outline
                        size=ButtonSize::Sm
                        on_click=move |_: ev::MouseEvent| answer(Answer::Refused)
                    >
                        <XIcon />
                        "Keep the old"
                        <Kbd class="ml-1">"N"</Kbd>
                    </Button>
                </Show>
                <div class="ml-auto flex items-center gap-1">
                    <Show
                        when={ move || review.read().waiting_count() > 0 }
                        fallback=move || {
                            view! {
                                <Button
                                    attr:id=start_id_of(&base.read_untracked())
                                    variant=ButtonVariant::Ghost
                                    size=ButtonSize::Sm
                                    on_click=start_again
                                >
                                    "Start again"
                                </Button>
                            }
                        }
                    >
                        <Button
                            variant=ButtonVariant::Ghost
                            size=ButtonSize::Sm
                            on_click=accept_rest
                        >
                            "Accept the rest"
                        </Button>
                    </Show>
                </div>
            </footer>
        </section>
    }
}

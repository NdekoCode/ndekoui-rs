use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::icons::{ArrowDownIcon, ArrowUpIcon, FileTextIcon};
use ndekoui_leptos::{cn, use_id};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::page_moves::reveal_in;

use super::parts::diff::{
    Kind, Line, NEW_FILE, OLD_FILE, Pair, Piece, count_of_kind, lines_between, pairs_of,
};
use super::parts::looks::{
    CARD, CODE, Counts, HEAD, NUMBER, mark_class_of, mark_of, number_text_of, piece_class_of,
    row_class_of,
};

const SIDE: &str = "min-w-0 flex-1 overflow-x-auto overscroll-x-contain focus-visible:ring-ring/25 outline-none focus-visible:ring-[3px] focus-visible:ring-inset";

const LINE: &str = "flex min-w-max transition-colors duration-150 data-lit:inset-ring-2 data-lit:inset-ring-primary/50";

const BLANK: &str = "bg-foreground/[0.03] h-6 w-full";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Side {
    Old,
    New,
}

impl Side {
    fn name(self) -> &'static str {
        match self {
            Side::Old => "Before",
            Side::New => "After",
        }
    }

    fn line_of(self, pair: &Pair) -> Option<Line> {
        match self {
            Side::Old => pair.old.clone(),
            Side::New => pair.new.clone(),
        }
    }

    fn hides(self) -> Kind {
        match self {
            Side::Old => Kind::Added,
            Side::New => Kind::Removed,
        }
    }

    fn number_of(self, line: &Line) -> Option<usize> {
        match self {
            Side::Old => line.old_number,
            Side::New => line.new_number,
        }
    }
}

fn all_pairs() -> Vec<Pair> {
    pairs_of(lines_between(OLD_FILE, NEW_FILE))
}

fn change_starts(pairs: &[Pair]) -> Vec<usize> {
    let mut starts = Vec::new();
    let mut was_change = false;
    for pair in pairs {
        let is_change = pair.is_change();
        if is_change && !was_change {
            starts.push(pair.index);
        }
        was_change = is_change;
    }
    starts
}

struct ShownPiece {
    index: usize,
    piece: Piece,
}

fn pieces_on(side: Side, pair: &Pair) -> Vec<ShownPiece> {
    let has_both = pair.old.is_some() && pair.new.is_some();
    let is_edit = pair.is_change() && has_both;
    let mut pieces = pair.pieces();
    pieces.retain(|piece| piece.kind != side.hides());
    if !is_edit {
        pieces.iter_mut().for_each(|piece| piece.kind = Kind::Same);
    }
    let shown = pieces.into_iter().enumerate();
    shown
        .map(|(index, piece)| ShownPiece { index, piece })
        .collect()
}

fn row_id_of(base: &str, side: Side, index: usize) -> String {
    format!("{base}-{}-{index}", side.name())
}

fn present_if(is_present: bool) -> Option<&'static str> {
    is_present.then_some("")
}

fn place_text_of(place: Option<usize>, count: usize) -> String {
    match place {
        Some(place) => format!("Change {} of {count}", place + 1),
        None => count_of(count, "change", None),
    }
}

#[component]
fn SideLine(
    side: Side,
    pair: Pair,
    base: RwSignal<String>,
    lit: RwSignal<Option<usize>>,
) -> impl IntoView {
    let index = pair.index;
    let line = side.line_of(&pair);
    let is_blank = line.is_none();
    let kind = line.as_ref().map(|line| line.kind).unwrap_or(Kind::Same);
    let number = line.as_ref().and_then(|line| side.number_of(line));
    let pair = RwSignal::new(pair);
    view! {
        <div id=row_id_of(&base.read_untracked(), side, index)>
            <Show
                when=move || is_blank
                fallback=move || {
                    view! {
                        <div
                            data-lit=move || present_if(*lit.read() == Some(index))
                            class=cn(&[LINE, row_class_of(kind)])
                        >
                            <span class=NUMBER>{number_text_of(number)}</span>
                            <span class=mark_class_of(kind)>{mark_of(kind)}</span>
                            <code class="pr-4 whitespace-pre">
                                <For
                                    each=move || pieces_on(side, &pair.read())
                                    key=|shown| shown.index
                                    let:shown
                                >
                                    <span class=piece_class_of(shown.piece.kind)>
                                        {shown.piece.text}
                                    </span>
                                </For>
                            </code>
                        </div>
                    }
                }
            >
                <div aria-hidden="true" class=BLANK></div>
            </Show>
        </div>
    }
}

#[component]
pub fn DiffViewer01() -> impl IntoView {
    let pairs = all_pairs();
    let starts = change_starts(&pairs);
    let lines = lines_between(OLD_FILE, NEW_FILE);
    let added = count_of_kind(&lines, Kind::Added);
    let removed = count_of_kind(&lines, Kind::Removed);
    let count = starts.len();
    let pairs = RwSignal::new(pairs);
    let starts = RwSignal::new(starts);
    let place = RwSignal::new(None::<usize>);
    let lit = RwSignal::new(None::<usize>);
    let id = use_id();
    let base = RwSignal::new(id);
    let go_to = move |next: usize| {
        let row = starts.read_untracked()[next];
        place.set(Some(next));
        lit.set(Some(row));
        reveal_in(
            &base.read_untracked(),
            &row_id_of(&base.read_untracked(), Side::New, row),
            48.0,
        );
    };
    let go_on = move |_: ev::MouseEvent| {
        let next = place
            .read_untracked()
            .map_or(0, |place| (place + 1) % count);
        go_to(next);
    };
    let go_back = move |_: ev::MouseEvent| {
        let next = place
            .read_untracked()
            .map_or(count - 1, |place| (place + count - 1) % count);
        go_to(next);
    };
    view! {
        <section aria-label="Two versions side by side" class=cn(&[CARD, "max-w-5xl"])>
            <header class=HEAD>
                <FileTextIcon class="text-muted-foreground size-4" />
                <h3 class="min-w-0 truncate font-mono text-xs font-medium">"src/prices.rs"</h3>
                <Counts added=added removed=removed />
                <div class="ml-auto flex items-center gap-1">
                    <p role="status" class="text-muted-foreground text-xs tabular-nums">
                        {move || place_text_of(*place.read(), count)}
                    </p>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label="Previous change"
                        on_click=go_back
                    >
                        <ArrowUpIcon />
                    </Button>
                    <Button
                        variant=ButtonVariant::Ghost
                        size=ButtonSize::IconSm
                        attr:aria-label="Next change"
                        on_click=go_on
                    >
                        <ArrowDownIcon />
                    </Button>
                </div>
            </header>
            <div
                id=base.read_untracked().clone()
                tabindex="0"
                role="region"
                aria-label="Lines"
                class=cn(&[CODE, "focus-visible:inset-ring-ring/40 flex max-h-96 flex-col overflow-y-auto outline-none focus-visible:inset-ring-2 md:flex-row md:items-start"])
            >
                <For each=move || [Side::Old, Side::New] key=|side| *side let:side>
                    <div
                        role="group"
                        tabindex="0"
                        aria-label=side.name()
                        class=cn(&[SIDE, "md:last:hairline-l border-border shrink-0 md:shrink"])
                    >
                        <p class="text-muted-foreground px-3 py-1 font-sans text-xs">
                            {side.name()}
                        </p>
                        <div class="w-max min-w-full">
                            <For each=move || pairs.read().clone() key=|pair| pair.index let:pair>
                                <SideLine side=side pair=pair base=base lit=lit />
                            </For>
                        </div>
                    </div>
                </For>
            </div>
        </section>
    }
}

use leptos::ev;
use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::{ChevronsUpDownIcon, FileTextIcon};

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::switch::Switch;

use super::parts::diff::{Kind, Line, NEW_FILE, OLD_FILE, count_of_kind, lines_between};
use super::parts::looks::{
    CARD, CODE, Counts, HEAD, NUMBER, mark_class_of, mark_of, number_text_of, row_class_of,
};

const AROUND: usize = 2;

const FOLD: &str = "bg-foreground/[0.03] text-muted-foreground hover:bg-foreground/[0.06] hover:text-foreground focus-visible:inset-ring-ring/40 flex h-8 w-full cursor-pointer items-center gap-2 px-4 font-sans text-xs outline-none transition-colors duration-150 focus-visible:inset-ring-2 [&_svg]:size-3.5";

#[derive(Clone, Debug, PartialEq)]
enum Block {
    Lines(Vec<Line>),
    Hidden(Vec<Line>),
}

impl Block {
    fn first(&self) -> usize {
        self.lines()
            .first()
            .map(|line| line.index)
            .unwrap_or_default()
    }

    fn lines(&self) -> &[Line] {
        match self {
            Block::Lines(lines) | Block::Hidden(lines) => lines,
        }
    }

    fn key(&self) -> String {
        let kind = usize::from(self.is_hidden());
        format!("{kind}-{}-{}", self.first(), self.lines().len())
    }

    fn is_hidden(&self) -> bool {
        matches!(self, Block::Hidden(_))
    }
}

fn is_near_change(lines: &[Line], index: usize) -> bool {
    let start = index.saturating_sub(AROUND);
    let end = (index + AROUND + 1).min(lines.len());
    lines[start..end].iter().any(|line| line.kind != Kind::Same)
}

fn blocks_of(lines: &[Line], opened: &[usize]) -> Vec<Block> {
    let mut groups: Vec<(bool, Vec<Line>)> = Vec::new();
    for line in lines {
        let is_hidden = !is_near_change(lines, line.index);
        match groups.last_mut() {
            Some((kind, group)) if *kind == is_hidden => group.push(line.clone()),
            _ => groups.push((is_hidden, vec![line.clone()])),
        }
    }
    let blocks = groups.into_iter().map(|(is_hidden, group)| {
        let is_opened = opened.contains(&group[0].index);
        if is_hidden && !is_opened {
            return Block::Hidden(group);
        }
        Block::Lines(group)
    });
    blocks.collect()
}

fn hidden_starts(lines: &[Line]) -> Vec<usize> {
    let blocks = blocks_of(lines, &[]).into_iter();
    blocks
        .filter(Block::is_hidden)
        .map(|block| block.first())
        .collect()
}

fn fold_text_of(count: usize) -> String {
    format!("Show {} without a change", count_of(count, "line", None))
}

fn wrap_class_of(wraps: bool) -> &'static str {
    if wraps {
        return "min-w-0 flex-1 pr-4 whitespace-pre-wrap wrap-anywhere";
    }
    "pr-4 whitespace-pre"
}

fn width_class_of(wraps: bool) -> &'static str {
    if wraps {
        return "w-full";
    }
    "w-max min-w-full"
}

#[component]
fn UnifiedLine(line: Line, wraps: RwSignal<bool>) -> impl IntoView {
    view! {
        <div class=cn(&["flex", row_class_of(line.kind)])>
            <span class=cn(&[NUMBER, "max-sm:hidden"])>{number_text_of(line.old_number)}</span>
            <span class=NUMBER>{number_text_of(line.new_number)}</span>
            <span class=mark_class_of(line.kind)>{mark_of(line.kind)}</span>
            <code class=move || wrap_class_of(*wraps.read())>{line.text}</code>
        </div>
    }
}

#[component]
fn BlockView(block: Block, opened: RwSignal<Vec<usize>>, wraps: RwSignal<bool>) -> impl IntoView {
    let is_hidden = block.is_hidden();
    let first = block.first();
    let count = block.lines().len();
    let lines = RwSignal::new(block.lines().to_vec());
    view! {
        <div>
            <Show
                when=move || is_hidden
                fallback=move || {
                    view! {
                        <For each=move || lines.read().clone() key=|line| line.index let:line>
                            <UnifiedLine line=line wraps=wraps />
                        </For>
                    }
                }
            >
                <button type="button" class=FOLD on:click=move |_| opened.write().push(first)>
                    <ChevronsUpDownIcon />
                    {fold_text_of(count)}
                </button>
            </Show>
        </div>
    }
}

#[component]
pub fn DiffViewer02() -> impl IntoView {
    let lines = lines_between(OLD_FILE, NEW_FILE);
    let added = count_of_kind(&lines, Kind::Added);
    let removed = count_of_kind(&lines, Kind::Removed);
    let lines = RwSignal::new(lines);
    let opened = RwSignal::new(Vec::<usize>::new());
    let wraps = RwSignal::new(false);
    let has_hidden = move || {
        let blocks = blocks_of(&lines.read(), &opened.read());
        blocks.iter().any(Block::is_hidden)
    };
    let toggle_all = move |_: ev::MouseEvent| {
        let starts = hidden_starts(&lines.read_untracked());
        let is_all_open = opened.read_untracked().len() >= starts.len();
        if is_all_open {
            opened.set(Vec::new());
            return;
        }
        opened.set(starts);
    };
    view! {
        <section aria-label="Changes in one column" class=cn(&[CARD, "max-w-3xl"])>
            <header class=HEAD>
                <FileTextIcon class="text-muted-foreground size-4" />
                <h3 class="min-w-0 truncate font-mono text-xs font-medium">"src/prices.rs"</h3>
                <Counts added=added removed=removed />
                <div class="ml-auto flex items-center gap-2">
                    <label class="flex cursor-pointer items-center gap-2 text-xs">
                        "Wrap"
                        <Switch
                            checked=Signal::derive(move || *wraps.read())
                            on_checked_change=move |next: bool| wraps.set(next)
                        />
                    </label>
                    <Button variant=ButtonVariant::Ghost size=ButtonSize::Sm on_click=toggle_all>
                        <Show
                            when=move || has_hidden()
                            fallback=move || {
                                view! {
                                    "Fold again"
                                }
                            }
                        >
                            "Show it all"
                        </Show>
                    </Button>
                    <CopyButton text=NEW_FILE label="Copy the new file" />
                </div>
            </header>
            <div
                tabindex="0"
                role="region"
                aria-label="Lines"
                class=cn(&[CODE, "focus-visible:inset-ring-ring/40 overflow-x-auto outline-none focus-visible:inset-ring-2"])
            >
                <div class=move || width_class_of(*wraps.read())>
                    <For
                        each=move || blocks_of(&lines.read(), &opened.read())
                        key=|block| block.key()
                        let:block
                    >
                        <BlockView block=block opened=opened wraps=wraps />
                    </For>
                </div>
            </div>
        </section>
    }
}

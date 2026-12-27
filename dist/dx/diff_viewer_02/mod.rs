use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::{ChevronsUpDownIcon, FileTextIcon};

use crate::components::words::count_of;
use crate::components::button::{Button, ButtonSize, ButtonVariant};
use crate::components::copy_button::CopyButton;
use crate::components::switch::Switch;

use self::parts::diff::{Kind, Line, NEW_FILE, OLD_FILE, count_of_kind, lines_between};
use self::parts::looks::{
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
fn UnifiedLine(line: Line, wraps: Signal<bool>) -> Element {
    rsx! {
        div { class: cn(&["flex", row_class_of(line.kind)]),
            span { class: cn(&[NUMBER, "max-sm:hidden"]), {number_text_of(line.old_number)} }
            span { class: NUMBER, {number_text_of(line.new_number)} }
            span { class: mark_class_of(line.kind), {mark_of(line.kind)} }
            code { class: wrap_class_of(*wraps.read()), {line.text} }
        }
    }
}

#[component]
fn BlockView(block: Block, mut opened: Signal<Vec<usize>>, wraps: Signal<bool>) -> Element {
    let is_hidden = block.is_hidden();
    let first = block.first();
    let count = block.lines().len();
    let lines = use_signal(|| block.lines().to_vec());
    rsx! {
        div {
            if is_hidden {
                button {
                    r#type: "button",
                    class: FOLD,
                    onclick: move |_| opened.write().push(first),
                    ChevronsUpDownIcon {}
                    {fold_text_of(count)}
                }
            } else {
                for line in lines.read().clone() {
                    UnifiedLine { key: "{line.index}", line, wraps }
                }
            }
        }
    }
}

#[component]
pub fn DiffViewer02() -> Element {
    let lines = lines_between(OLD_FILE, NEW_FILE);
    let added = count_of_kind(&lines, Kind::Added);
    let removed = count_of_kind(&lines, Kind::Removed);
    let lines = use_signal(|| lines);
    let mut opened = use_signal(Vec::<usize>::new);
    let mut wraps = use_signal(|| false);
    let has_hidden = move || {
        let blocks = blocks_of(&lines.read(), &opened.read());
        blocks.iter().any(Block::is_hidden)
    };
    let toggle_all = move |_: MouseEvent| {
        let starts = hidden_starts(&lines.peek());
        let is_all_open = opened.peek().len() >= starts.len();
        if is_all_open {
            opened.set(Vec::new());
            return;
        }
        opened.set(starts);
    };
    rsx! {
        section { aria_label: "Changes in one column", class: cn(&[CARD, "max-w-3xl"]),
            header { class: HEAD,
                FileTextIcon { class: "text-muted-foreground size-4" }
                h3 { class: "min-w-0 truncate font-mono text-xs font-medium", "src/prices.rs" }
                Counts { added, removed }
                div { class: "ml-auto flex items-center gap-2",
                    label { class: "flex cursor-pointer items-center gap-2 text-xs",
                        "Wrap"
                        Switch {
                            checked: *wraps.read(),
                            on_checked_change: move |next: bool| wraps.set(next),
                        }
                    }
                    Button {
                        variant: ButtonVariant::Ghost,
                        size: ButtonSize::Sm,
                        onclick: toggle_all,
                        if has_hidden() {
                            "Show it all"
                        } else {
                            "Fold again"
                        }
                    }
                    CopyButton { text: NEW_FILE, label: "Copy the new file" }
                }
            }
            div {
                tabindex: "0",
                role: "region",
                aria_label: "Lines",
                class: cn(&[CODE, "focus-visible:inset-ring-ring/40 overflow-x-auto outline-none focus-visible:inset-ring-2"]),
                div { class: width_class_of(*wraps.read()),
                    for block in blocks_of(&lines.read(), &opened.read()) {
                        BlockView { key: "{block.key()}", block, opened, wraps }
                    }
                }
            }
        }
    }
}

/// The parts this component shares with others of its category.
pub mod parts;

use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ChevronsUpDownIcon, FileTextIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::copy_button::CopyButton;
use crate::components::ui::switch::Switch;

use super::parts::diff::{Kind, Line, NEW_FILE, OLD_FILE, count_of_kind, lines_between};
use super::parts::looks::{
    Counts, card_look, code_look, head_look, mark_look_of, mark_of, number_look, number_text_of,
    row_look_of,
};

const AROUND: usize = 2;

fn fold_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .text_color(theme().muted_foreground)
        .flex()
        .h_8()
        .w_full()
        .cursor_pointer()
        .items_center()
        .gap_2()
        .px_4()
        .font_family(FONT)
        .text_xs()
        .line_height(rems(1.0))
        .transition(Moves::COLORS, 150, Curve::Default)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.06))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.inset_ring(px(2.0), theme().ring.opacity(0.4)))
        .svg_look(|look| look.size_3p5())
}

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

fn wrap_look_of(wraps: bool) -> Look {
    if wraps {
        return Look::new().min_w_0().flex_1().pr_4().whitespace_normal();
    }
    Look::new().pr_4().whitespace_nowrap()
}

fn width_look_of(wraps: bool) -> Look {
    if wraps {
        return Look::new().w_full();
    }
    Look::new().w_fit().min_w_full()
}

struct UnifiedLine {
    key: Key,
    line: Line,
    wraps: Signal<bool>,
}

component!(UnifiedLine);

impl UnifiedLine {
    #[track_caller]
    pub fn new(line: Line, wraps: Signal<bool>) -> Self {
        Self {
            key: Key::here(),
            line,
            wraps,
        }
    }
}

impl RenderOnce for UnifiedLine {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { line, wraps, .. } = self;

        div()
            .look(cn([Look::new().flex(), row_look_of(line.kind)]))
            .child(
                div()
                    .look(cn([
                        number_look(),
                        Look::new().max_sm(|look| look.hidden()),
                    ]))
                    .child(number_text_of(line.old_number)),
            )
            .child(
                div()
                    .look(number_look())
                    .child(number_text_of(line.new_number)),
            )
            .child(
                div()
                    .look(mark_look_of(line.kind))
                    .child(mark_of(line.kind)),
            )
            .child(
                div()
                    .look(cn([
                        Look::new().font_family(MONO),
                        wrap_look_of(*wraps.read()),
                    ]))
                    .child(line.text.clone()),
            )
    }
}

struct BlockView {
    key: Key,
    block: Block,
    opened: Signal<Vec<usize>>,
    wraps: Signal<bool>,
}

component!(BlockView);

impl BlockView {
    #[track_caller]
    pub fn new(block: Block, opened: Signal<Vec<usize>>, wraps: Signal<bool>) -> Self {
        Self {
            key: Key::here(),
            block,
            opened,
            wraps,
        }
    }
}

impl RenderOnce for BlockView {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            block,
            opened,
            wraps,
            ..
        } = self;

        let is_hidden = block.is_hidden();
        let first = block.first();
        let count = block.lines().len();
        let lines = use_signal(window, cx, || block.lines().to_vec());
        div().map(|parent| {
            if is_hidden {
                return parent.child(
                    html::button()
                        .look(fold_look())
                        .on_click(move |_| opened.write().push(first))
                        .child(ChevronsUpDownIcon::new())
                        .child(fold_text_of(count)),
                );
            }
            parent.children(
                lines
                    .read()
                    .clone()
                    .into_iter()
                    .map(|line| UnifiedLine::new(line.clone(), wraps).key(line.index)),
            )
        })
    }
}

pub struct DiffViewer02 {
    key: Key,
}

component!(DiffViewer02);
ndekoui_gpui::default_new!(DiffViewer02);

#[allow(dead_code)]
impl DiffViewer02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DiffViewer02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let lines = lines_between(OLD_FILE, NEW_FILE);
        let added = count_of_kind(&lines, Kind::Added);
        let removed = count_of_kind(&lines, Kind::Removed);
        let lines = use_signal(window, cx, || lines);
        let opened = use_signal(window, cx, Vec::<usize>::new);
        let wraps = use_signal(window, cx, || false);
        let has_hidden = {
            let lines = lines.clone();
            let opened = opened.clone();
            move || {
                let blocks = blocks_of(&lines.read(), &opened.read());
                blocks.iter().any(Block::is_hidden)
            }
        };
        let toggle_all = {
            let lines = lines.clone();
            let opened = opened.clone();
            move |_: ClickEvent| {
                let starts = hidden_starts(&lines.peek());
                let is_all_open = opened.peek().len() >= starts.len();
                if is_all_open {
                    opened.set(Vec::new());
                    return;
                }
                opened.set(starts);
            }
        };
        div()
            .look(cn([card_look(), Look::new().max_w(rems(48.0))]))
            .role(Role::Region)
            .aria_label("Changes in one column")
            .child(
                div()
                    .look(head_look())
                    .child(
                        FileTextIcon::new()
                            .look(Look::new().text_color(theme().muted_foreground).size_4()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .min_w_0()
                                    .truncate()
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("src/prices.rs"),
                    )
                    .child(Counts::new().added(added).removed(removed))
                    .child(
                        div()
                            .look(Look::new().ml_auto().flex().items_center().gap_2())
                            .child(
                                html::label()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .cursor_pointer()
                                            .items_center()
                                            .gap_2()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Wrap")
                                    .child(Switch::new().checked(*wraps.read()).on_checked_change(
                                        {
                                            let wraps = wraps.clone();
                                            move |next: bool| wraps.set(next)
                                        },
                                    )),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Sm)
                                    .on_click(toggle_all)
                                    .map(|parent| {
                                        if has_hidden() {
                                            return parent.child("Show it all");
                                        }
                                        parent.child("Fold again")
                                    }),
                            )
                            .child(CopyButton::new().text(NEW_FILE).label("Copy the new file")),
                    ),
            )
            .child(
                html::tag()
                    .look(cn([
                        code_look(),
                        Look::new().overflow_x_scroll().focus_visible(|look| {
                            look.inset_ring(px(2.0), theme().ring.opacity(0.4))
                        }),
                    ]))
                    .tabindex(0)
                    .role(Role::Region)
                    .aria_label("Lines")
                    .child(
                        div().look(width_look_of(*wraps.read())).children(
                            blocks_of(&lines.read(), &opened.read())
                                .into_iter()
                                .map(|block| {
                                    BlockView::new(block.clone(), opened, wraps).key(block.key())
                                }),
                        ),
                    ),
            )
    }
}

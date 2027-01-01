use gpui::{ClickEvent, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{ArrowDownIcon, ArrowUpIcon, FileTextIcon};
use ndekoui_gpui::prelude::*;

use crate::components::lib::words::count_of;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::page_moves::reveal_in;

use super::parts::diff::{
    Kind, Line, NEW_FILE, OLD_FILE, Pair, Piece, count_of_kind, lines_between, pairs_of,
};
use super::parts::looks::{
    Counts, card_look, code_look, head_look, mark_look_of, mark_of, number_look, number_text_of,
    piece_look_of, row_look_of,
};

/// Side by side, the lines scroll in the box around them.
const UNLIMITED_PX: f32 = 10_000.0;

fn side_look() -> Look {
    Look::new()
        .min_w_0()
        .flex_1()
        .overflow_x_scroll()
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)).ring_inset())
}

fn line_look() -> Look {
    Look::new()
        .flex()
        .min_w_fit()
        .transition(Moves::COLORS, 150, Curve::Default)
        .when_data("lit", |look| {
            look.inset_ring(px(2.0), theme().primary.opacity(0.5))
        })
}

fn blank_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.03))
        .h_6()
        .w_full()
}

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

fn pieces_on(side: Side, pair: &Pair) -> Vec<Piece> {
    let has_both = pair.old.is_some() && pair.new.is_some();
    let is_edit = pair.is_change() && has_both;
    let mut pieces = pair.pieces();
    pieces.retain(|piece| piece.kind != side.hides());
    if !is_edit {
        pieces.iter_mut().for_each(|piece| piece.kind = Kind::Same);
    }
    pieces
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

#[allow(dead_code)]
struct SideLine {
    key: Key,
    side: Side,
    pair: Pair,
    base: Signal<String>,
    lit: Signal<Option<usize>>,
}

component!(SideLine);

#[allow(dead_code)]
impl SideLine {
    #[track_caller]
    pub fn new(side: Side, pair: Pair, base: Signal<String>, lit: Signal<Option<usize>>) -> Self {
        Self {
            key: Key::here(),
            side,
            pair,
            base,
            lit,
        }
    }
}

impl RenderOnce for SideLine {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            side, pair, lit, ..
        } = self;

        let index = pair.index;
        let line = side.line_of(&pair);
        let is_blank = line.is_none();
        let kind = line.as_ref().map(|line| line.kind).unwrap_or(Kind::Same);
        let number = line.as_ref().and_then(|line| side.number_of(line));
        let pair = use_signal(window, cx, || pair);
        div().map(|parent| {
            if is_blank {
                return parent.child(div().look(blank_look()).data("aria-hidden", true));
            }
            parent.child(
                html::tag()
                    .look(cn([line_look(), row_look_of(kind)]))
                    .data("lit", present_if(*lit.read() == Some(index)).is_some())
                    .child(div().look(number_look()).child(number_text_of(number)))
                    .child(div().look(mark_look_of(kind)).child(mark_of(kind)))
                    .child(
                        html::sentence()
                            .look(cn([
                                Look::new().font_family(MONO),
                                Look::new().pr_4().whitespace_nowrap(),
                            ]))
                            .children(pieces_on(side, &pair.read()).into_iter().map(|shown| {
                                div()
                                    .look(piece_look_of(shown.kind))
                                    .child(shown.text.clone())
                            })),
                    ),
            )
        })
    }
}

pub struct DiffViewer01 {
    key: Key,
}

component!(DiffViewer01);
ndekoui_gpui::default_new!(DiffViewer01);

#[allow(dead_code)]
impl DiffViewer01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for DiffViewer01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let pairs = all_pairs();
        let starts = change_starts(&pairs);
        let lines = lines_between(OLD_FILE, NEW_FILE);
        let added = count_of_kind(&lines, Kind::Added);
        let removed = count_of_kind(&lines, Kind::Removed);
        let count = starts.len();
        let pairs = use_signal(window, cx, || pairs);
        let starts = use_signal(window, cx, || starts);
        let place = use_signal(window, cx, || None::<usize>);
        let lit = use_signal(window, cx, || None::<usize>);
        let id = use_id(window, cx);
        let base = use_signal(window, cx, || id);
        let go_to = {
            let base = base.clone();
            let lit = lit.clone();
            let place = place.clone();
            move |next: usize| {
                let row = starts.peek()[next];
                place.set(Some(next));
                lit.set(Some(row));
                reveal_in(&base.peek(), &row_id_of(&base.peek(), Side::New, row), 48.0);
            }
        };
        let go_on = {
            let count = count.clone();
            let go_to = go_to.clone();
            let place = place.clone();
            move |_: ClickEvent| {
                let next = place.peek().map_or(0, |place| (place + 1) % count);
                go_to(next);
            }
        };
        let go_back = {
            let count = count.clone();
            let place = place.clone();
            move |_: ClickEvent| {
                let next = place
                    .peek()
                    .map_or(count - 1, |place| (place + count - 1) % count);
                go_to(next);
            }
        };
        div()
            .look(cn([card_look(), Look::new().max_w(rems(64.0))]))
            .role(Role::Region)
            .aria_label("Two versions side by side")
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
                            .look(Look::new().ml_auto().flex().items_center().gap_1())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0))
                                            .tabular(),
                                    )
                                    .role(Role::Status)
                                    .child(place_text_of(*place.read(), count)),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label("Previous change")
                                    .on_click(go_back)
                                    .child(ArrowUpIcon::new()),
                            )
                            .child(
                                Button::new()
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::IconSm)
                                    .aria_label("Next change")
                                    .on_click(go_on)
                                    .child(ArrowDownIcon::new()),
                            ),
                    ),
            )
            .child(
                html::tag()
                    .look(cn([
                        code_look(),
                        Look::new()
                            .flex()
                            .max_h_96()
                            .flex_col()
                            .overflow_y_scroll()
                            .focus_visible(|look| {
                                look.inset_ring(px(2.0), theme().ring.opacity(0.4))
                            })
                            .md(|look| look.flex_row().items_start()),
                    ]))
                    .id(base.peek().clone())
                    .tabindex(0)
                    .role(Role::Region)
                    .aria_label("Lines")
                    .children([Side::Old, Side::New].into_iter().map(|side| {
                        html::tag()
                            .key(format!("{side:?}"))
                            .look(cn([
                                side_look(),
                                Look::new()
                                    .border_color(theme().border)
                                    .flex_shrink_0()
                                    .max_h_48()
                                    .overflow_y_scroll()
                                    .md(|look| {
                                        look.max_h(px(UNLIMITED_PX))
                                            .flex_shrink_1()
                                            .last(|look| look.hairline_l())
                                    }),
                            ]))
                            .role(Role::Group)
                            .tabindex(0)
                            .aria_label(side.name())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .px_3()
                                            .py_1()
                                            .font_family(FONT)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(side.name()),
                            )
                            .child(div().look(Look::new().w_fit().min_w_full()).children(
                                pairs.read().clone().into_iter().map(|pair| {
                                    SideLine::new(side, pair.clone(), base, lit).key(pair.index)
                                }),
                            ))
                    })),
            )
    }
}

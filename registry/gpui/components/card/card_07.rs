use gpui::{Empty, Role};
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{CheckCheckIcon, ClockIcon, FolderIcon, Icon, ZapIcon};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::spoken_unless;
use crate::components::ui::card::Card;
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::segments::{Segment, Segments};

use super::parts::deck::wrap_index;
use super::parts::sample_note::SampleNote;
use super::parts::use_card_demo::use_card_demo;

#[derive(Clone, Copy)]
pub struct WeekFigure {
    pub id: &'static str,
    pub name: &'static str,
    pub value: &'static str,
    pub unit: Option<&'static str>,
    pub detail: &'static str,
    pub icon: Icon,
}

impl PartialEq for WeekFigure {
    fn eq(&self, other: &Self) -> bool {
        let is_same_figure = self.id == other.id;
        let reads_same = self.value == other.value;
        is_same_figure && reads_same
    }
}

const AWAY_PX: isize = 84;

fn wheel_peek_look() -> Look {
    Look::new()
        .var("peek", px(52.0))
        .at_container(px(288.0), |look| look.var("peek", px(46.0)))
}

fn row_look() -> Look {
    Look::new()
        .absolute()
        .left_0()
        .right_0()
        .top_1_2()
        .mt_neg_7()
        .flex()
        .h(rems(3.5))
        .flex_wrap()
        .content_center()
        .items_center()
        .gap_x_3()
        .px_3()
        .transition(Moves::MOVE | Moves::OPACITY, 500, Curve::InOutStrong)
        .at_container(px(288.0), |look| look.flex_nowrap())
}

fn faded_ends_look() -> Look {
    Look::new()
        .mask_fade(Edge::Top, px(0.0), rems(1.75))
        .mask_fade(Edge::Bottom, px(0.0), rems(1.75))
}

fn front_look() -> Look {
    Look::new().translate_y(px(0.0)).scale(1.0).opacity(1.0)
}

#[derive(Clone, Copy, PartialEq)]
pub struct WeekFiguresHandle {
    step: CopyValue<Option<Signal<isize>>>,
}

impl WeekFiguresHandle {
    pub fn next(&self) {
        let Some(step) = self.step.cloned() else {
            return;
        };
        step.with_mut(|current| *current += 1);
    }
}

#[track_caller]
fn use_week_figures_handle(window: &mut Window, cx: &mut App) -> WeekFiguresHandle {
    let step = use_hook(window, cx, || CopyValue::new(None));
    WeekFiguresHandle { step }
}

fn row_style_of(offset: isize) -> Look {
    let distance = offset.abs();
    let side = offset.signum();
    if distance == 0 {
        return front_look();
    }
    if distance == 1 {
        return Look::new()
            .using(move |look, vars| {
                let peek = vars.px("peek");
                look.translate_y(peek * side as f32)
            })
            .scale(0.86)
            .opacity(0.4);
    }
    let shift = side * AWAY_PX;
    Look::new()
        .translate_y(px(shift as f32))
        .scale(0.8)
        .opacity(0.0)
}

fn reach_of(count: usize) -> isize {
    if count < 2 {
        return 0;
    }
    let farthest_turn = count / 2;
    let reach = farthest_turn + 1;
    reach as isize
}

fn offsets_of(reach: isize) -> Vec<isize> {
    let range = -reach..=reach;
    range.collect()
}

fn shortest_turn_of(from: usize, to: usize, count: usize) -> isize {
    let to = to as isize;
    let from = from as isize;
    let gap = to - from;
    let ahead = wrap_index(gap, count);
    let behind = count - ahead;
    if ahead <= behind {
        return ahead as isize;
    }
    let behind = behind as isize;
    -behind
}

fn amount_of(figure: &WeekFigure) -> String {
    let Some(unit) = figure.unit else {
        return figure.value.to_string();
    };
    format!("{} {unit}", figure.value)
}

fn spoken_figure_of(figure: &WeekFigure) -> String {
    let amount = amount_of(figure);
    format!("{}: {amount}, {}", figure.name, figure.detail)
}

struct FigureRow {
    key: Key,
    figure: WeekFigure,
    offset: isize,
}

component!(FigureRow);

impl FigureRow {
    #[track_caller]
    pub fn new(figure: WeekFigure) -> Self {
        Self {
            key: Key::here(),
            figure,
            offset: 0,
        }
    }

    pub fn offset(mut self, offset: isize) -> Self {
        self.offset = offset;
        self
    }
}

impl RenderOnce for FigureRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { figure, offset, .. } = self;

        let style = row_style_of(offset);
        let glyph = (figure.icon).draw().into_any_element();
        div()
            .look(cn([style, row_look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .keycap_3d()
                            .text_color(theme().muted_foreground)
                            .hidden()
                            .size_8()
                            .flex_shrink_0()
                            .items_center()
                            .justify_center()
                            .rounded(theme().radius_lg)
                            .at_container(px(288.0), |look| look.flex())
                            .svg_look(|look| look.size_4()),
                    )
                    .child(glyph),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_1()
                            .items_baseline()
                            .gap_1p5(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_2xl()
                                    .line_height(rems(1.75))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .tabular(),
                            )
                            .child(figure.value),
                    )
                    .when_some(figure.unit, |parent, unit| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .truncate()
                                        .text_size(px(13.0)),
                                )
                                .child(unit),
                        )
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_w_0()
                            .flex_basis(relative(1.0))
                            .items_baseline()
                            .gap_1p5()
                            .at_container(px(288.0), |look| {
                                look.block().flex_basis(auto()).text_right()
                            }),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .block()
                                    .truncate()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(figure.name),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .block()
                                    .truncate()
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(figure.detail),
                    ),
            )
    }
}

struct WeekFigures {
    key: Key,
    title: String,
    period: String,
    figures: Vec<WeekFigure>,
    note: Option<String>,
    handle: Option<WeekFiguresHandle>,
    is_silent: bool,
}

component!(WeekFigures);

impl WeekFigures {
    #[track_caller]
    pub fn new(figures: Vec<WeekFigure>) -> Self {
        Self {
            key: Key::here(),
            title: String::new(),
            period: String::new(),
            figures,
            note: None,
            handle: None,
            is_silent: false,
        }
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    pub fn period(mut self, period: impl Into<String>) -> Self {
        self.period = period.into();
        self
    }

    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = Some(note.into());
        self
    }

    pub fn handle(mut self, handle: WeekFiguresHandle) -> Self {
        self.handle = Some(handle);
        self
    }

    pub fn is_silent(mut self, is_silent: bool) -> Self {
        self.is_silent = is_silent;
        self
    }
}

impl RenderOnce for WeekFigures {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            title,
            period,
            figures,
            note,
            handle,
            is_silent,
            ..
        } = self;

        let step = use_signal(window, cx, || 0_isize);
        if let Some(handle) = handle {
            let kept = handle.step;
            kept.set(Some(step));
        }
        let count = figures.len();
        let current = step();
        let active_index = wrap_index(current, count);
        let Some(active) = figures.get(active_index).copied() else {
            return Empty.into_any_element();
        };
        let reach = reach_of(count);
        let offsets = offsets_of(reach);
        let mut rows = Vec::new();
        for offset in offsets {
            let position = current + offset;
            let index = wrap_index(position, count);
            let figure = figures[index];
            rows.push((position, figure, offset));
        }
        let segments: Vec<Segment> = figures
            .iter()
            .map(|figure| Segment {
                value: figure.id.to_string(),
                label: figure.name.to_string(),
                is_disabled: false,
            })
            .collect();
        let picked = figures.clone();
        let pick = move |figure_id: String| {
            let found = picked.iter().position(|figure| figure.id == figure_id);
            let Some(target) = found else {
                return;
            };
            let from = wrap_index(*step.peek(), count);
            let turn = shortest_turn_of(from, target, count);
            step.with_mut(|current| *current += turn);
        };
        let spoken = spoken_figure_of(&active);
        let message = spoken_unless(is_silent, &spoken).to_string();
        let wheel_look = cn([
            Look::new().relative().h(rems(9.0)).overflow_hidden(),
            faded_ends_look(),
            wheel_peek_look(),
        ]);
        Card::new()
            .look(Look::new().container().relative().w_full().gap_4().p_5())
            .role(Role::Group)
            .child(
                div()
                    .look(Look::new().flex().items_start().justify_between().gap_3())
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(title),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(period),
                            ),
                    )
                    .when_some(note, |parent, text| {
                        parent.child(SampleNote::new().text(text))
                    }),
            )
            .child(
                div()
                    .look(wheel_look)
                    .data("aria-hidden", true)
                    .child(
                        div().look(
                            Look::new()
                                .bg(theme().foreground.opacity(0.04))
                                .absolute()
                                .left_0()
                                .right_0()
                                .top_1_2()
                                .mt_neg_7()
                                .h(rems(3.5))
                                .rounded(theme().radius_lg),
                        ),
                    )
                    .children(rows.into_iter().map(|(position, figure, offset)| {
                        FigureRow::new(figure)
                            .key(position.to_string())
                            .offset(offset)
                    })),
            )
            .child(
                div()
                    .look(Look::new().sr_only())
                    .children(figures.into_iter().map(|figure| {
                        div().id(figure.id).child(div().child(figure.name)).child(
                            html::inline()
                                .child(amount_of(&figure))
                                .child(format!(", {}", figure.detail)),
                        )
                    })),
            )
            .child(
                Segments::new()
                    .look(Look::new().w_full())
                    .value(active.id)
                    .segments(segments)
                    .on_value_change(pick)
                    .label("Figure in front")
                    .item_look(Look::new().below_container(px(256.0), |look| look.px_1())),
            )
            .child(LiveRegion::new().message(message))
            .into_any_element()
    }
}

fn figures() -> Vec<WeekFigure> {
    vec![
        WeekFigure {
            id: "focus",
            name: "Focus",
            value: "18h 40m",
            unit: None,
            detail: "of 24h planned",
            icon: ClockIcon,
        },
        WeekFigure {
            id: "tasks",
            name: "Tasks",
            value: "23",
            unit: Some("done"),
            detail: "4 more than last week",
            icon: CheckCheckIcon,
        },
        WeekFigure {
            id: "streak",
            name: "Streak",
            value: "9",
            unit: Some("days"),
            detail: "longest this quarter",
            icon: ZapIcon,
        },
        WeekFigure {
            id: "projects",
            name: "Projects",
            value: "4",
            unit: Some("active"),
            detail: "with time logged",
            icon: FolderIcon,
        },
    ]
}

pub struct Card07 {
    key: Key,
}

component!(Card07);
ndekoui_gpui::default_new!(Card07);

#[allow(dead_code)]
impl Card07 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Card07 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let wheel = use_week_figures_handle(window, cx);
        let demo = use_card_demo(
            window,
            cx,
            vec![AutoplayStep::new(2200.0, {
                let wheel = wheel.clone();
                move || wheel.next()
            })],
            AutoplayOptions::new().loop_after(0.0),
        );
        div()
            .look(cn([
                Look::new().min_h(rems(17.5)).w_full().max_w(rems(21.0)),
                Look::new().min_h(demo.kept.min_height()),
            ]))
            .child(
                WeekFigures::new(figures())
                    .title("This week")
                    .period("Nov 9 to 15")
                    .note("Illustrative")
                    .handle(wheel)
                    .is_silent(demo.is_autoplaying()),
            )
            .child(demo.autoplay.probe())
            .child(demo.kept.probe())
    }
}

use std::cmp::Ordering;

use gpui::Role;
use ndekoui_gpui::icons::{
    Icon, Link2Icon, MailIcon, MousePointerClickIcon, SearchIcon, Share2Icon,
};
use ndekoui_gpui::motion::{Transition, use_layout_slide};
use ndekoui_gpui::prelude::*;

use crate::components::hooks::use_autoplay::{AutoplayOptions, AutoplayStep};
use crate::components::lib::demonstration::hold;
use crate::components::lib::motion_presets::{EASE_IN_OUT_STRONG, INSTANT};
use crate::components::ui::segments::{Segment, Segments};

use super::parts::chart_card::ChartCard;
use super::parts::corners::{
    ROUNDED_ENDS, ROUNDED_LEFT, ROUNDED_RIGHT, ROUNDED_TOP, corners_style_of,
};
use super::parts::data_table::{DataRow, DataTable};
use super::parts::format::{format_count, js_number};
use super::parts::use_chart_demo::use_chart_demo;
use super::parts::wrapping_roll::WrappingRoll;

#[derive(Clone, Copy, Debug, PartialEq)]
enum ShiftView {
    List,
    Bars,
    Change,
}

struct ShiftSource {
    id: &'static str,
    name: &'static str,
    icon: Icon,
    value: f64,
    change: f64,
}

struct ViewLooks {
    list: fn() -> Look,
    item: fn() -> Look,
    icon: fn() -> Look,
    name: fn() -> Look,
    value: fn() -> Look,
    change: fn() -> Look,
    bar: fn() -> Look,
    zero: fn() -> Look,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Bounds {
    value: f64,
    change: f64,
}

#[derive(Clone, Debug, PartialEq)]
struct Reading {
    headline: String,
    detail: String,
}

const BAR_AREA_PX: f64 = 116.0;

const GLIDE: Transition = Transition::tween(0.42, EASE_IN_OUT_STRONG);

const TITLE: &str = "Where visitors come from";

const NOTE: &str = "Illustrative";

const UNIT: &str = "visits";

const PERIOD: &str = "this week";

fn icon_look() -> Look {
    Look::new()
        .keycap_3d()
        .text_color(theme().muted_foreground)
        .flex()
        .size_7()
        .flex_shrink_0()
        .items_center()
        .justify_center()
        .rounded(theme().radius_md)
}

fn figure_look() -> Look {
    Look::new()
        .tabular()
        .transition(Moves::COLORS, 200, Curve::Default)
}

static LIST_LOOKS: ViewLooks = ViewLooks {
    list: || Look::new().flex().flex_col(),
    item: || {
        Look::new()
            .grid()
            .grid_columns(&[Track::Auto, Track::Fr(1.0), Track::Auto, Track::Rem(2.5)])
            .items_center()
            .gap_x_2()
            .gap_y_1()
            .py_1p5()
            .at_container(px(320.0), |look| {
                look.grid_columns(&[Track::Auto, Track::Fr(1.0), Track::Auto, Track::Rem(3.0)])
                    .gap_x_3()
            })
    },
    icon: || Look::new().row_span(2),
    name: || {
        Look::new()
            .col_start(2)
            .row_start(1)
            .truncate()
            .text_size(px(13.0))
    },
    value: || {
        Look::new()
            .col_start(3)
            .row_start(1)
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM)
    },
    change: || {
        Look::new()
            .text_color(theme().muted_foreground)
            .col_start(4)
            .row_start(1)
            .text_right()
            .text_xs()
            .line_height(rems(1.0))
    },
    bar: || Look::new().col_start(2).col_end(5).row_start(2).h_1(),
    zero: || Look::new().hidden(),
};

static BARS_LOOKS: ViewLooks = ViewLooks {
    list: || Look::new().grid().items_end().gap_1p5(),
    item: || {
        Look::new()
            .flex()
            .min_w_0()
            .flex_col()
            .items_center()
            .gap_1p5()
    },
    icon: || Look::new().order(3),
    name: || {
        Look::new()
            .sr_only()
            .order(4)
            .text_center()
            .text_size(px(11.0))
            .at_container(px(384.0), |look| {
                look.relative().visible().h_auto().w_full().truncate()
            })
    },
    value: || {
        Look::new()
            .order(1)
            .text_xs()
            .line_height(rems(1.0))
            .font_weight(FontWeight::MEDIUM)
            .at_container(px(384.0), |look| look.text_size(px(13.0)))
    },
    change: || {
        Look::new()
            .text_color(theme().muted_foreground)
            .order(5)
            .text_size(px(11.0))
    },
    bar: || Look::new().order(2).w_6().max_w_full(),
    zero: || Look::new().hidden(),
};

static CHANGE_LOOKS: ViewLooks = ViewLooks {
    list: || Look::new().flex().flex_col(),
    item: || {
        Look::new()
            .grid()
            .grid_columns(&[
                Track::Auto,
                Track::Rem(4.5),
                Track::Fr(1.0),
                Track::Rem(2.5),
            ])
            .items_center()
            .gap_x_2()
            .py_1p5()
            .at_container(px(320.0), |look| {
                look.grid_columns(&[
                    Track::Auto,
                    Track::Rem(5.5),
                    Track::Fr(1.0),
                    Track::Rem(3.0),
                ])
                .gap_x_3()
            })
    },
    icon: || Look::new().row_span(2),
    name: || {
        Look::new()
            .col_start(2)
            .row_start(1)
            .truncate()
            .text_size(px(13.0))
    },
    value: || {
        Look::new()
            .text_color(theme().muted_foreground)
            .col_start(2)
            .row_start(2)
            .text_size(px(11.0))
    },
    change: || {
        Look::new()
            .col_start(4)
            .row_start(1)
            .row_span(2)
            .text_right()
            .text_size(px(13.0))
            .font_weight(FontWeight::MEDIUM)
    },
    bar: || Look::new().col_start(3).row_start(1).row_span(2).h_3(),
    zero: || {
        Look::new()
            .bg(theme().foreground.opacity(0.2))
            .col_start(3)
            .row_start(1)
            .row_span(2)
            .h_full()
            .w_px()
            .mx_auto()
    },
};

static SOURCES: [ShiftSource; 5] = [
    ShiftSource {
        id: "search",
        name: "Search",
        icon: SearchIcon,
        value: 4212.0,
        change: 12.0,
    },
    ShiftSource {
        id: "direct",
        name: "Direct",
        icon: MousePointerClickIcon,
        value: 2870.0,
        change: 3.0,
    },
    ShiftSource {
        id: "referral",
        name: "Referral",
        icon: Link2Icon,
        value: 1640.0,
        change: -4.0,
    },
    ShiftSource {
        id: "social",
        name: "Social",
        icon: Share2Icon,
        value: 1105.0,
        change: -9.0,
    },
    ShiftSource {
        id: "newsletter",
        name: "Newsletter",
        icon: MailIcon,
        value: 760.0,
        change: 31.0,
    },
];

fn glide_of(should_reduce_motion: bool) -> Transition {
    if should_reduce_motion {
        return INSTANT;
    }
    GLIDE
}

fn looks_of(view: ShiftView) -> &'static ViewLooks {
    match view {
        ShiftView::List => &LIST_LOOKS,
        ShiftView::Bars => &BARS_LOOKS,
        ShiftView::Change => &CHANGE_LOOKS,
    }
}

fn view_id_of(view: ShiftView) -> &'static str {
    match view {
        ShiftView::List => "list",
        ShiftView::Bars => "bars",
        ShiftView::Change => "change",
    }
}

fn view_of(id: &str) -> ShiftView {
    match id {
        "bars" => ShiftView::Bars,
        "change" => ShiftView::Change,
        _ => ShiftView::List,
    }
}

fn views() -> Vec<Segment> {
    vec![
        Segment::new("list", "List"),
        Segment::new("bars", "Bars"),
        Segment::new("change", "Change"),
    ]
}

fn largest_of(values: &[f64]) -> f64 {
    let mut largest: f64 = 1.0;
    for value in values {
        largest = largest.max(*value);
    }
    largest
}

fn bounds_of(sources: &[ShiftSource]) -> Bounds {
    let values: Vec<f64> = sources.iter().map(|source| source.value).collect();
    let changes: Vec<f64> = sources.iter().map(|source| source.change.abs()).collect();
    Bounds {
        value: largest_of(&values),
        change: largest_of(&changes),
    }
}

fn change_bar_style_of(source: &ShiftSource, bounds: Bounds) -> Look {
    let size = source.change.abs();
    let reach = size / bounds.change;
    let half = reach * 0.5;
    let width = relative(half as f32);
    if source.change >= 0.0 {
        let corners = corners_style_of(ROUNDED_RIGHT);
        return cn([Look::new().ml_1_2().w(width), corners]);
    }
    let start = (0.5 - half) as f32;
    let corners = corners_style_of(ROUNDED_LEFT);
    cn([Look::new().ml(relative(start)).w(width), corners])
}

fn bar_style_of(source: &ShiftSource, view: ShiftView, bounds: Bounds) -> Look {
    let share = source.value / bounds.value;
    if view == ShiftView::Bars {
        let height = share * BAR_AREA_PX;
        let size = px(height as f32);
        let corners = corners_style_of(ROUNDED_TOP);
        return cn([Look::new().h(size), corners]);
    }
    if view == ShiftView::Change {
        return change_bar_style_of(source, bounds);
    }
    let width = relative(share as f32);
    let corners = corners_style_of(ROUNDED_ENDS);
    cn([Look::new().w(width), corners])
}

fn bar_tone_of(source: &ShiftSource, view: ShiftView) -> Look {
    let has_fallen = source.change < 0.0;
    let shows_change = view == ShiftView::Change;
    let is_fall_shown = has_fallen && shows_change;
    if is_fall_shown {
        return Look::new().bg(theme().destructive);
    }
    Look::new().bg(theme().primary)
}

fn change_text_of(change: f64) -> String {
    let figure = js_number(change);
    if change > 0.0 {
        return format!("+{figure}%");
    }
    format!("{figure}%")
}

fn by_change(first: &&'static ShiftSource, second: &&'static ShiftSource) -> Ordering {
    let order = second.change.partial_cmp(&first.change);
    order.unwrap_or(Ordering::Equal)
}

fn by_value(first: &&'static ShiftSource, second: &&'static ShiftSource) -> Ordering {
    let order = second.value.partial_cmp(&first.value);
    order.unwrap_or(Ordering::Equal)
}

fn ordered_for(view: ShiftView) -> Vec<&'static ShiftSource> {
    let mut ordered: Vec<&'static ShiftSource> = SOURCES.iter().collect();
    if view == ShiftView::Change {
        ordered.sort_by(by_change);
        return ordered;
    }
    ordered.sort_by(by_value);
    ordered
}

fn fall_of(source: Option<&ShiftSource>) -> String {
    let Some(source) = source else {
        return String::from("No source fell");
    };
    let has_fallen = source.change < 0.0;
    if !has_fallen {
        return String::from("No source fell");
    }
    let size = js_number(source.change.abs());
    format!("{} fell the most, down {size}%", source.name)
}

fn reading_of(view: ShiftView) -> Reading {
    let by_value = ordered_for(ShiftView::List);
    let by_change = ordered_for(ShiftView::Change);
    let (Some(largest), Some(riser)) = (by_value.first(), by_change.first()) else {
        return Reading {
            headline: String::from("No source yet"),
            detail: String::new(),
        };
    };
    if view == ShiftView::Change {
        let faller = by_change.last().copied();
        let rise = js_number(riser.change);
        return Reading {
            headline: format!("{} grew the fastest, up {rise}%", riser.name),
            detail: fall_of(faller),
        };
    }
    let amount = format_count(largest.value);
    Reading {
        headline: format!("{} brings the most {UNIT}", largest.name),
        detail: format!("{amount} {PERIOD}"),
    }
}

fn summary_of(reading: &Reading) -> String {
    format!("{}. {}.", reading.headline, reading.detail)
}

fn list_style_of(view: ShiftView, count: usize) -> Option<Look> {
    if view == ShiftView::Bars {
        let columns = Look::new().grid_cols(count as u16);
        return Some(columns);
    }
    None
}

fn rows_of(view: ShiftView) -> Vec<DataRow> {
    ordered_for(view)
        .into_iter()
        .map(|source| DataRow {
            id: source.id.to_string(),
            label: source.name.to_string(),
            cells: vec![format_count(source.value), change_text_of(source.change)],
        })
        .collect()
}

fn columns_of() -> Vec<String> {
    vec![
        String::from("Source"),
        UNIT.to_string(),
        String::from("Change on the period before"),
    ]
}

fn glyph_of(icon: Icon) -> AnyElement {
    icon.draw().look(Look::new().size_3p5()).into_any_element()
}

struct SourceShift {
    key: Key,
    view: ShiftView,
    on_view_change: EventHandler<ShiftView>,
}

component!(SourceShift);

impl SourceShift {
    #[track_caller]
    pub fn new(view: ShiftView) -> Self {
        Self {
            key: Key::here(),
            view,
            on_view_change: Callback::new(|_| {}),
        }
    }

    pub fn on_view_change(mut self, on_view_change: impl Fn(ShiftView) + 'static) -> Self {
        self.on_view_change = Callback::new(on_view_change);
        self
    }
}

impl RenderOnce for SourceShift {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            view,
            on_view_change,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let slide = use_layout_slide(window, cx);
        slide.follow(view_id_of(view), &glide_of(reduce), reduce);
        let bounds = bounds_of(&SOURCES);
        let ordered = ordered_for(view);
        let reading = reading_of(view);
        let summary = summary_of(&reading);
        let looks = looks_of(view);
        let list_style = list_style_of(view, ordered.len());
        let caption = format!("{TITLE}, {PERIOD}");
        ChartCard::new()
            .look(Look::new().w_full())
            .title(TITLE)
            .note(NOTE)
            .summary(summary)
            .actions(
                Segments::new()
                    .value(view_id_of(view))
                    .segments(views())
                    .on_value_change(move |id: String| on_view_change.call(view_of(&id)))
                    .label("How to read the sources")
                    .into_any_element(),
            )
            .child(
                div()
                    .look(Look::new().flex().flex_col())
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(WrappingRoll::new().text(reading.headline.clone())),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0))
                                    .tabular(),
                            )
                            .child(WrappingRoll::new().text(reading.detail.clone())),
                    ),
            )
            .child(
                div()
                    .look(cn([(looks.list)(), list_style.unwrap_or_default()]))
                    .role(Role::List)
                    .children(ordered.iter().copied().map(|source| {
                        div()
                            .id(source.id)
                            .look((looks.item)())
                            .child(
                                div()
                                    .look(cn([icon_look(), (looks.icon)()]))
                                    .data("aria-hidden", true)
                                    .child(glyph_of(source.icon)),
                            )
                            .child(
                                div()
                                    .look(cn([Look::new().min_w_0(), (looks.name)()]))
                                    .child(source.name),
                            )
                            .child(
                                div()
                                    .look(cn([figure_look(), (looks.value)()]))
                                    .child(format_count(source.value)),
                            )
                            .child(
                                div()
                                    .look(cn([figure_look(), (looks.change)()]))
                                    .child(change_text_of(source.change)),
                            )
                            .child(div().look((looks.zero)()).data("aria-hidden", true))
                            .child(
                                div()
                                    .look(cn([
                                        cn([
                                            Look::new().transition(
                                                Moves::COLORS,
                                                300,
                                                Curve::Default,
                                            ),
                                            bar_tone_of(source, view),
                                            (looks.bar)(),
                                        ]),
                                        bar_style_of(source, view, bounds),
                                    ]))
                                    .data("aria-hidden", true),
                            )
                    })),
            )
            .child(DataTable::new(columns_of(), rows_of(view)).caption(caption))
    }
}

pub struct Chart08 {
    key: Key,
}

component!(Chart08);
ndekoui_gpui::default_new!(Chart08);

#[allow(dead_code)]
impl Chart08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Chart08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let view = use_signal(window, cx, || ShiftView::List);
        let steps = vec![
            AutoplayStep::new(2200.0, {
                let view = view.clone();
                move || view.set(ShiftView::Bars)
            }),
            AutoplayStep::new(2800.0, {
                let view = view.clone();
                move || view.set(ShiftView::Change)
            }),
            AutoplayStep::new(2800.0, {
                let view = view.clone();
                move || view.set(ShiftView::List)
            }),
            AutoplayStep::new(1200.0, hold),
        ];
        let options = AutoplayOptions::new().loop_after(1600.0).on_reset({
            let view = view.clone();
            move || view.set(ShiftView::List)
        });
        let (demo, kept) = use_chart_demo(window, cx, steps, options);
        div()
            .look(cn([
                Look::new()
                    .flex()
                    .min_h(rems(23.0))
                    .w_full()
                    .max_w(rems(26.0)),
                Look::new().min_h(kept.min_height()),
            ]))
            .child(SourceShift::new(view()).on_view_change(move |next: ShiftView| view.set(next)))
            .child(demo.probe())
            .child(kept.probe())
    }
}

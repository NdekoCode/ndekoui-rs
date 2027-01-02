use gpui::Role;
use ndekoui_gpui::prelude::*;

use crate::components::ui::avatar::Avatar;

use super::parts::people::{Member, member_by_id};
use super::parts::segments::{Segment, Segments};
use super::parts::sliding_count::SlidingCount;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Load {
    member_id: &'static str,
    capacity_hours: usize,
    this_week_hours: usize,
    next_week_hours: usize,
}

const WEEK_SEGMENTS: [Segment; 2] = [("this", "This week"), ("next", "Next week")];

const LOADS: [Load; 5] = [
    Load {
        member_id: "amara",
        capacity_hours: 40,
        this_week_hours: 34,
        next_week_hours: 30,
    },
    Load {
        member_id: "leo",
        capacity_hours: 40,
        this_week_hours: 38,
        next_week_hours: 42,
    },
    Load {
        member_id: "sana",
        capacity_hours: 40,
        this_week_hours: 44,
        next_week_hours: 36,
    },
    Load {
        member_id: "tomas",
        capacity_hours: 32,
        this_week_hours: 22,
        next_week_hours: 28,
    },
    Load {
        member_id: "mei",
        capacity_hours: 20,
        this_week_hours: 12,
        next_week_hours: 18,
    },
];

fn fill_look() -> Look {
    Look::new()
        .block()
        .h_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE | Moves::COLORS, 300, Curve::OutStrong)
}

fn hours_of(hours: usize) -> String {
    format!("{hours}h")
}

fn planned_of(load: Load, week: &str) -> usize {
    if week == "next" {
        return load.next_week_hours;
    }
    load.this_week_hours
}

fn share_of(planned: usize, capacity: usize) -> f64 {
    let share = planned as f64 / capacity as f64;
    share.min(1.0)
}

fn is_over_of(planned: usize, capacity: usize) -> bool {
    planned > capacity
}

fn fill_tone_of(is_over: bool) -> Look {
    if is_over {
        return Look::new().bg(theme().warning);
    }
    Look::new().bg(theme().primary)
}

fn count_tone_of(is_over: bool) -> Look {
    if is_over {
        return Look::new().text_color(theme().warning_foreground);
    }
    Look::new()
}

fn load_label_of(member: Member, planned: usize, capacity: usize) -> String {
    let is_over = is_over_of(planned, capacity);
    if is_over {
        return format!(
            "{}: {planned} of {capacity} hours planned, over capacity",
            member.name
        );
    }
    format!("{}: {planned} of {capacity} hours planned", member.name)
}

fn total_planned_of(week: &str) -> usize {
    LOADS.iter().map(|load| planned_of(*load, week)).sum()
}

fn total_capacity() -> usize {
    LOADS.iter().map(|load| load.capacity_hours).sum()
}

struct LoadRow {
    key: Key,
    load: Load,
    week: &'static str,
}

component!(LoadRow);

impl LoadRow {
    #[track_caller]
    pub fn new(load: Load) -> Self {
        Self {
            key: Key::here(),
            load,
            week: "",
        }
    }

    pub fn week(mut self, week: &'static str) -> Self {
        self.week = week;
        self
    }
}

impl RenderOnce for LoadRow {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { load, week, .. } = self;

        let member = member_by_id(load.member_id);
        let capacity = load.capacity_hours;
        let planned = planned_of(load, week);
        let is_over = is_over_of(planned, capacity);
        let share = share_of(planned, capacity);
        let fill_style = Look::new().scale_x(share as f32);
        let own_fill_look = cn([fill_look(), fill_tone_of(is_over)]);
        let count_look = cn([
            Look::new().font_weight(FontWeight::MEDIUM).transition(
                Moves::COLORS,
                300,
                Curve::Default,
            ),
            count_tone_of(is_over),
        ]);
        let label = load_label_of(member, planned, capacity);
        div()
            .look(
                Look::new()
                    .grid()
                    .grid_columns(&[Track::UpTo(9.0), Track::Fr(1.0), Track::Rem(4.5)])
                    .items_center()
                    .gap_3()
                    .py_2(),
            )
            .child(
                div()
                    .look(Look::new().flex().min_w_0().items_center().gap_2p5())
                    .child(Avatar::new().look(Look::new().size_7()).seed(member.name))
                    .child(
                        div()
                            .look(Look::new().min_w_0())
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .block()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(member.name),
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
                                    .child(member.title),
                            ),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.06))
                            .block()
                            .h_1p5()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .role(Role::Image)
                    .aria_label(label)
                    .child(div().look(cn([fill_style, own_fill_look]))),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .justify_end()
                            .text_size(px(13.0))
                            .tabular(),
                    )
                    .data("aria-hidden", true)
                    .child(SlidingCount::new(hours_of).look(count_look).value(planned))
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(format!("\u{a0}/ {capacity}h")),
                    ),
            )
    }
}

pub struct Teams08 {
    key: Key,
}

component!(Teams08);
ndekoui_gpui::default_new!(Teams08);

#[allow(dead_code)]
impl Teams08 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Teams08 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let week = use_signal(window, cx, || "this");
        let current = week();
        let total_planned = total_planned_of(current);
        div()
            .look(
                Look::new()
                    .bg(theme().card)
                    .ring(theme().hairline, theme().border)
                    .w_full()
                    .max_w(rems(34.0))
                    .rounded(theme().radius_xl)
                    .p_4()
                    .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04))
                        .blur_radius(px(2.0))]),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_start()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_sm()
                                            .line_height(rems(1.25))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child("Workload"),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child("Planned hours against each capacity · Illustrative"),
                            ),
                    )
                    .child(
                        Segments::new(&WEEK_SEGMENTS)
                            .value(current)
                            .on_value_change(move |value: &'static str| week.set(value))
                            .label("Week"),
                    ),
            )
            .child(
                div()
                    .look(Look::new().mt_3())
                    .role(Role::List)
                    .aria_label("Members")
                    .children(
                        LOADS
                            .into_iter()
                            .map(|load| LoadRow::new(load).key(load.member_id).week(current)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .mt_2()
                            .flex()
                            .items_center()
                            .justify_end()
                            .gap_1()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .child("Team")
                    .child(
                        SlidingCount::new(hours_of)
                            .look(
                                Look::new()
                                    .text_color(theme().foreground)
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .value(total_planned),
                    )
                    .child(format!("planned of {}h", total_capacity())),
            )
    }
}

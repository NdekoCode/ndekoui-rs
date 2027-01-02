use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{Transition, TravelGroup, use_travel, use_travel_group};
use ndekoui_gpui::prelude::*;

use crate::components::lib::motion_presets::spring_of;

use super::data::{Member, Period};
use super::parts::{IssueTypeGem, PresenceAvatar, SlidingFigure, format_minutes, role_label_of};

const WEEK_TARGET_MINUTES: f64 = 2400.0;

fn row_look() -> Look {
    Look::new()
        .relative()
        .grid()
        .w_full()
        .cursor_pointer()
        .grid_columns(&[Track::Fr(1.0), Track::Rem(5.5)])
        .items_center()
        .gap_x_4()
        .gap_y_1()
        .rounded(theme().radius_lg)
        .px_3()
        .py_2p5()
        .text_left()
        .hover(|look| look.bg(theme().foreground.opacity(0.03)))
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .md(|look| look.grid_columns(&[Track::UpTo(13.0), Track::Fr(1.0), Track::Rem(7.0)]))
}

fn bar_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .block()
        .h_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
}

fn minutes_of(member: &Member, period: Period) -> usize {
    match period {
        Period::This => member.minutes.this,
        Period::Last => member.minutes.last,
    }
}

fn share_of(minutes: usize) -> f64 {
    let tracked = minutes as f64;
    let share = tracked / WEEK_TARGET_MINUTES;
    share.min(1.0)
}

fn bar_style_of(minutes: usize) -> Look {
    let share = share_of(minutes);
    Look::new().scale_x(share as f32)
}

struct MemberTaskCell {
    key: Key,
    member: Member,
}

component!(MemberTaskCell);

impl MemberTaskCell {
    #[track_caller]
    pub fn new(member: Member) -> Self {
        Self {
            key: Key::here(),
            member,
        }
    }
}

impl RenderOnce for MemberTaskCell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { member, .. } = self;

        let Some(task) = member.task else {
            return div()
                .look(
                    Look::new()
                        .text_color(theme().muted_foreground)
                        .text_xs()
                        .line_height(rems(1.0)),
                )
                .child("No task in progress")
                .into_any_element();
        };
        div()
            .look(Look::new().flex().min_w_0().items_center().gap_1p5())
            .child(IssueTypeGem::new(task.issue_type))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .flex_shrink_0()
                            .text_xs()
                            .line_height(rems(1.0))
                            .tabular(),
                    )
                    .child(task.key),
            )
            .child(
                div()
                    .look(Look::new().truncate().text_size(px(13.0)))
                    .child(task.title),
            )
            .into_any_element()
    }
}

struct Indicator {
    key: Key,
    travel: TravelGroup,
    transition: Transition,
}

component!(Indicator);

impl Indicator {
    #[track_caller]
    pub fn new(travel: TravelGroup, transition: Transition) -> Self {
        Self {
            key: Key::here(),
            travel,
            transition,
        }
    }
}

impl RenderOnce for Indicator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            travel, transition, ..
        } = self;

        let indicator = use_travel(window, cx, travel, transition);
        div()
            .look(
                Look::new()
                    .bg(theme().foreground.opacity(0.05))
                    .absolute()
                    .inset_0()
                    .rounded(theme().radius_lg),
            )
            .data("aria-hidden", true)
            .carried(indicator)
    }
}

struct MemberRow {
    key: Key,
    member: Member,
    period: Period,
    is_selected: bool,
    indicator: TravelGroup,
    on_toggle: EventHandler<&'static str>,
}

component!(MemberRow);

impl MemberRow {
    #[track_caller]
    pub fn new(member: Member, period: Period, indicator: TravelGroup) -> Self {
        Self {
            key: Key::here(),
            member,
            period,
            is_selected: false,
            indicator,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn is_selected(mut self, is_selected: bool) -> Self {
        self.is_selected = is_selected;
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for MemberRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            member,
            period,
            is_selected,
            indicator,
            on_toggle,
            ..
        } = self;

        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let transition = spring_of(should_reduce_motion());
        let minutes = minutes_of(&member, period);
        let bar_style = bar_style_of(minutes);
        let member_id = member.id;
        let role_label = role_label_of(member.role);
        let title = member.title;
        let role_line = format!("{role_label} · {title}");
        div()
            .look(Look::new().relative())
            .when(is_selected, |parent| {
                parent.child(Indicator::new(indicator, transition))
            })
            .child(
                html::button()
                    .look(row_look())
                    .aria_pressed(is_selected)
                    .on_click(move |_| on_toggle.call(member_id))
                    .child(
                        div()
                            .look(Look::new().flex().min_w_0().items_center().gap_3())
                            .child(PresenceAvatar::new(member))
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
                                            .child(role_line),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .col_span(2)
                                    .row_start(2)
                                    .min_w_0()
                                    .pl_11()
                                    .md(|look| look.col_span(1).row_start(1).pl_0()),
                            )
                            .child(MemberTaskCell::new(member)),
                    )
                    .child(
                        div()
                            .look(Look::new().flex().flex_col().items_end().gap_1p5())
                            .child(
                                SlidingFigure::new(format_minutes)
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .value(minutes),
                            )
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .bg(theme().foreground.opacity(0.06))
                                            .block()
                                            .h_1()
                                            .w_full()
                                            .overflow_hidden()
                                            .rounded_full(),
                                    )
                                    .data("aria-hidden", true)
                                    .child(div().look(cn([bar_style, bar_look()]))),
                            ),
                    ),
            )
    }
}

pub struct MemberList {
    key: Key,
    members: &'static [Member],
    period: Period,
    selected_id: Option<&'static str>,
    on_toggle: EventHandler<&'static str>,
}

component!(MemberList);

#[allow(dead_code)]
impl MemberList {
    #[track_caller]
    pub fn new(members: &'static [Member], period: Period) -> Self {
        Self {
            key: Key::here(),
            members,
            period,
            selected_id: None,
            on_toggle: Callback::new(|_| {}),
        }
    }

    pub fn selected_id(mut self, selected_id: &'static str) -> Self {
        self.selected_id = Some(selected_id);
        self
    }

    pub fn on_toggle(mut self, on_toggle: impl Fn(&'static str) + 'static) -> Self {
        self.on_toggle = Callback::new(on_toggle);
        self
    }
}

impl RenderOnce for MemberList {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            members,
            period,
            selected_id,
            on_toggle,
            ..
        } = self;

        let indicator = use_travel_group(window, cx);
        div()
            .look(Look::new().flex().flex_col())
            .role(Role::List)
            .aria_label("Members")
            .children(members.iter().copied().map(|member| {
                MemberRow::new(member, period, indicator)
                    .key(member.id)
                    .is_selected(selected_id == Some(member.id))
                    .on_toggle({
                        let on_toggle = on_toggle.clone();
                        move |event| on_toggle.call(event)
                    })
            }))
    }
}

use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_presence, use_presence_list, use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};

use super::parts::activity_model::{
    ActivityDay, ActivityEvent, ActivityKind, TASK_HISTORY, change_of, comment_of, days_of,
    kind_of, newest_first,
};
use super::parts::event_parts::{ActorName, ChangeDetail, EventGlyph, sentence_of};
use super::parts::motion_parts::{RollingCount, height_presence_of};
use super::parts::time::clock_of;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FilterId {
    Properties,
    People,
    Schedule,
    Comments,
}

#[derive(Clone, Copy, PartialEq)]
struct Filter {
    id: FilterId,
    label: &'static str,
}

const FILTERS: [Filter; 4] = [
    Filter {
        id: FilterId::Properties,
        label: "Properties",
    },
    Filter {
        id: FilterId::People,
        label: "People",
    },
    Filter {
        id: FilterId::Schedule,
        label: "Schedule",
    },
    Filter {
        id: FilterId::Comments,
        label: "Comments",
    },
];

const ALL_FILTERS: [FilterId; 4] = [
    FilterId::Properties,
    FilterId::People,
    FilterId::Schedule,
    FilterId::Comments,
];

fn chip_look() -> Look {
    Look::new()
        .text_color(theme().muted_foreground)
        .flex()
        .h_7()
        .cursor_pointer()
        .items_center()
        .gap_1p5()
        .rounded_full()
        .px_2p5()
        .text_xs()
        .line_height(rems(1.0))
        .font_weight(FontWeight::MEDIUM)
        .transition(Moves::COLORS | Moves::MOVE, 150, Curve::OutStrong)
        .hover(|look| {
            look.bg(theme().foreground.opacity(0.04))
                .text_color(theme().foreground)
        })
        .focus_visible(|look| look.ring(px(3.0), theme().ring.opacity(0.25)))
        .active(|look| look.scale(0.97))
}

fn chip_active_look() -> Look {
    Look::new()
        .bg(theme().foreground.opacity(0.06))
        .text_color(theme().foreground)
        .hover(|look| look.bg(theme().foreground.opacity(0.08)))
}

fn empty_look() -> Look {
    Look::new()
        .hairline_border()
        .border_color(theme().foreground.opacity(0.2))
        .mt_3()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .rounded(theme().radius_xl)
        .border_dashed()
        .px_4()
        .py_5()
        .text_center()
}

fn filter_of_kind(kind: ActivityKind) -> FilterId {
    match kind {
        ActivityKind::Created => FilterId::Properties,
        ActivityKind::Status => FilterId::Properties,
        ActivityKind::Priority => FilterId::Properties,
        ActivityKind::Label => FilterId::Properties,
        ActivityKind::Assignee => FilterId::People,
        ActivityKind::Estimate => FilterId::Schedule,
        ActivityKind::Due => FilterId::Schedule,
        ActivityKind::Comment => FilterId::Comments,
    }
}

fn filter_of(event: &ActivityEvent) -> FilterId {
    let kind = kind_of(event);
    filter_of_kind(kind)
}

fn count_of(filter: FilterId) -> usize {
    let events = TASK_HISTORY.iter();
    let matching = events.filter(|event| filter_of(event) == filter);
    matching.count()
}

fn toggled(active: &[FilterId], filter: FilterId) -> Vec<FilterId> {
    let is_active = active.contains(&filter);
    if is_active {
        let kept = active.iter().filter(|current| **current != filter);
        return kept.copied().collect();
    }
    let mut next = active.to_vec();
    next.push(filter);
    next
}

fn is_shown(event: &ActivityEvent, active: &[FilterId]) -> bool {
    let filter = filter_of(event);
    active.contains(&filter)
}

fn shown_events_of(active: &[FilterId]) -> Vec<ActivityEvent> {
    let mut events = TASK_HISTORY.to_vec();
    events.retain(|event| is_shown(event, active));
    events
}

fn days_shown_of(events: &[ActivityEvent]) -> Vec<ActivityDay> {
    let newest = newest_first(events);
    days_of(&newest)
}

fn chip_look_of(is_active: bool) -> Look {
    if is_active {
        return cn([chip_look(), chip_active_look()]);
    }
    chip_look()
}

struct FilterChip {
    key: Key,
    filter: Filter,
    active: Signal<Vec<FilterId>>,
}

component!(FilterChip);

impl FilterChip {
    #[track_caller]
    pub fn new(filter: Filter, active: Signal<Vec<FilterId>>) -> Self {
        Self {
            key: Key::here(),
            filter,
            active,
        }
    }
}

impl RenderOnce for FilterChip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { filter, active, .. } = self;

        let active = active;
        let is_active = active.read().contains(&filter.id);
        let toggle = {
            let filter = filter.clone();
            move |_| {
                let next = toggled(&active.peek(), filter.id);
                active.set(next);
            }
        };
        html::button()
            .look(chip_look_of(is_active))
            .aria_pressed(is_active)
            .on_click(toggle)
            .child(filter.label)
            .child(
                div()
                    .look(Look::new().text_color(theme().muted_foreground).tabular())
                    .child(count_of(filter.id).to_string()),
            )
    }
}

struct FeedRow {
    key: Key,
    event: ActivityEvent,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(FeedRow);

impl FeedRow {
    #[track_caller]
    pub fn new(event: ActivityEvent, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            event,
            presence,
            motion,
        }
    }
}

impl RenderOnce for FeedRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            event,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let detail = change_of(&event);
        let comment = comment_of(&event);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().gap_3().py_1p5())
                    .child(EventGlyph::new(kind_of(&event)))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1().pt_0p5())
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .text_size(px(13.0))
                                            .line_height(rems(1.25)),
                                    )
                                    .child(ActorName::new().actor_id(event.actor_id))
                                    .child(" ")
                                    .child(sentence_of(&event))
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .ml_2()
                                                    .text_xs()
                                                    .line_height(rems(1.0))
                                                    .tabular(),
                                            )
                                            .child(clock_of(event.at)),
                                    ),
                            )
                            .when_some(detail, |parent, change| {
                                parent.child(ChangeDetail::new(change).look(Look::new().mt_1()))
                            })
                            .when_some(comment, |parent, body| {
                                parent.child(
                                    div()
                                        .look(
                                            Look::new()
                                                .mt_1()
                                                .text_size(px(13.0))
                                                .line_height(rems(1.25)),
                                        )
                                        .child(body),
                                )
                            }),
                    ),
            )
            .carried(presence)
    }
}

struct DayGroup {
    key: Key,
    day: ActivityDay,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(DayGroup);

impl DayGroup {
    #[track_caller]
    pub fn new(day: ActivityDay, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            day,
            presence,
            motion,
        }
    }
}

impl RenderOnce for DayGroup {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            day,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let list = use_presence_list(
            window,
            cx,
            &day.events,
            |event: &ActivityEvent| event.id,
            PresenceMode::Sync,
        );
        let rows = list.rows();
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(
                        Look::new()
                            .text_color(theme().muted_foreground)
                            .pt_3()
                            .pb_1()
                            .text_xs()
                            .line_height(rems(1.0))
                            .font_weight(FontWeight::MEDIUM),
                    )
                    .child(day.label.clone()),
            )
            .child(
                div().look(Look::new()).role(Role::List).children(
                    rows.into_iter()
                        .map(|row| FeedRow::new(row.item, row.presence, motion).key(row.key)),
                ),
            )
            .carried(presence)
    }
}

pub struct Activity02 {
    key: Key,
}

component!(Activity02);
ndekoui_gpui::default_new!(Activity02);

#[allow(dead_code)]
impl Activity02 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Activity02 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active = use_signal(window, cx, || ALL_FILTERS.to_vec());
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let motion = height_presence_of(should_reduce_motion());
        let shown = shown_events_of(&active.read());
        let shown_count = shown.len();
        let is_empty = shown.is_empty();
        let days = days_shown_of(&shown);
        let day_list = use_presence_list(
            window,
            cx,
            &days,
            |day: &ActivityDay| day.key.clone(),
            PresenceMode::Sync,
        );
        let day_rows = day_list.rows();
        let empty = use_presence(window, cx, is_empty, motion);
        let total = TASK_HISTORY.len();
        div()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .role(Role::Region)
            .aria_label("Activity")
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .items_baseline()
                            .justify_between()
                            .gap_3(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_sm()
                                    .line_height(rems(1.25))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child("Activity"),
                    )
                    .child(
                        html::inline()
                            .look(
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            )
                            .child(RollingCount::new().value(shown_count))
                            .child(format!(" of {total} shown")),
                    ),
            )
            .child(
                div()
                    .look(Look::new().mt_3().flex().flex_wrap().gap_1())
                    .role(Role::Group)
                    .aria_label("Kinds of activity to show")
                    .children(
                        FILTERS
                            .into_iter()
                            .map(|filter| FilterChip::new(filter, active).key(filter.label)),
                    ),
            )
            .child(
                div().look(Look::new().mt_1()).role(Role::List).children(
                    day_rows.into_iter().map(|row| {
                        DayGroup::new(row.item, row.presence, motion).key(row.key.clone())
                    }),
                ),
            )
            .when(empty.is_mounted(), |parent| {
                parent.child(
                    div()
                        .look(cn([Look::new().overflow_hidden(), empty.look()]))
                        .child(
                            div()
                                .look(empty_look())
                                .child(
                                    div()
                                        .look(
                                            Look::new()
                                                .text_color(theme().muted_foreground)
                                                .text_size(px(13.0)),
                                        )
                                        .child("No activity matches these filters"),
                                )
                                .child(
                                    Button::new()
                                        .variant(ButtonVariant::Outline)
                                        .size(ButtonSize::Sm)
                                        .on_click(move |_| active.set(ALL_FILTERS.to_vec()))
                                        .child("Show everything"),
                                ),
                        )
                        .carried(empty),
                )
            })
    }
}

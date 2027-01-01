use gpui::Role;
use ndekoui_gpui::html;
use ndekoui_gpui::icons::{PauseIcon, PlayIcon};
use ndekoui_gpui::motion::{
    PresenceMode, PresenceMotion, PresenceRow, use_layout_slide, use_presence_list,
    use_row_presence,
};
use ndekoui_gpui::prelude::*;

use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use super::parts::glyphs::PersonAvatar;
use super::parts::motion_parts::{ENTER, RollingCount, height_presence_of};
use super::parts::people::{Person, person_of};
use super::parts::time::{duration_label_of, relative_time_of};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Range {
    Today,
    Week,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TimerState {
    Tracking,
    Paused,
    Away,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WorkEntry {
    person_id: &'static str,
    task_key: &'static str,
    task_title: &'static str,
    minutes: usize,
    last_at: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WorkRowData {
    entry: WorkEntry,
    longest: usize,
}

const TODAY: [WorkEntry; 4] = [
    WorkEntry {
        person_id: "leo",
        task_key: "MOS-214",
        task_title: "Export invoices as CSV",
        minutes: 185,
        last_at: "2026-11-05T10:58:00",
    },
    WorkEntry {
        person_id: "sana",
        task_key: "MOS-217",
        task_title: "Filters on the quarterly report",
        minutes: 140,
        last_at: "2026-11-05T10:31:00",
    },
    WorkEntry {
        person_id: "tomas",
        task_key: "MOS-209",
        task_title: "Review the refund flow copy",
        minutes: 95,
        last_at: "2026-11-05T10:56:00",
    },
    WorkEntry {
        person_id: "mei",
        task_key: "MOS-201",
        task_title: "Onboarding checklist emails",
        minutes: 50,
        last_at: "2026-11-05T09:20:00",
    },
];

const WEEK: [WorkEntry; 6] = [
    WorkEntry {
        person_id: "leo",
        task_key: "MOS-214",
        task_title: "Export invoices as CSV",
        minutes: 640,
        last_at: "2026-11-05T10:58:00",
    },
    WorkEntry {
        person_id: "sana",
        task_key: "MOS-217",
        task_title: "Filters on the quarterly report",
        minutes: 515,
        last_at: "2026-11-05T10:31:00",
    },
    WorkEntry {
        person_id: "mei",
        task_key: "MOS-201",
        task_title: "Onboarding checklist emails",
        minutes: 410,
        last_at: "2026-11-05T09:20:00",
    },
    WorkEntry {
        person_id: "tomas",
        task_key: "MOS-209",
        task_title: "Review the refund flow copy",
        minutes: 330,
        last_at: "2026-11-05T10:56:00",
    },
    WorkEntry {
        person_id: "jonah",
        task_key: "MOS-198",
        task_title: "Archive old workspaces",
        minutes: 260,
        last_at: "2026-11-04T17:45:00",
    },
    WorkEntry {
        person_id: "amara",
        task_key: "MOS-205",
        task_title: "Billing settings layout",
        minutes: 220,
        last_at: "2026-11-03T15:10:00",
    },
];

fn badge_tracking_look() -> Look {
    Look::new()
        .bg(theme().card)
        .text_color(theme().success_foreground)
        .ring(px(2.0), theme().card)
        .absolute()
        .right_neg_0p5()
        .bottom_neg_0p5()
        .flex()
        .size_3p5()
        .items_center()
        .justify_center()
        .rounded_full()
}

fn badge_paused_look() -> Look {
    Look::new()
        .bg(theme().card)
        .text_color(theme().warning_foreground)
        .ring(px(2.0), theme().card)
        .absolute()
        .right_neg_0p5()
        .bottom_neg_0p5()
        .flex()
        .size_3p5()
        .items_center()
        .justify_center()
        .rounded_full()
}

fn bar_look() -> Look {
    Look::new()
        .bg(theme().primary)
        .block()
        .h_full()
        .w_full()
        .origin(0.0, 0.5)
        .rounded_full()
        .transition(Moves::MOVE, 300, Curve::OutStrong)
}

const BADGE_STROKE: f64 = 2.5;

fn entries_of(range: Range) -> &'static [WorkEntry] {
    match range {
        Range::Today => &TODAY,
        Range::Week => &WEEK,
    }
}

fn total_label_of(range: Range) -> &'static str {
    match range {
        Range::Today => "tracked today",
        Range::Week => "tracked this week",
    }
}

fn range_value_of(range: Range) -> &'static str {
    match range {
        Range::Today => "today",
        Range::Week => "week",
    }
}

fn range_of(value: &str) -> Option<Range> {
    match value {
        "today" => Some(Range::Today),
        "week" => Some(Range::Week),
        _ => None,
    }
}

fn total_of(entries: &[WorkEntry]) -> usize {
    let minutes = entries.iter().map(|entry| entry.minutes);
    minutes.sum()
}

fn longest_of(entries: &[WorkEntry]) -> usize {
    let minutes = entries.iter().map(|entry| entry.minutes);
    let longest = minutes.max().unwrap_or(0);
    longest.max(1)
}

fn tracking_of(person_id: &str) -> TimerState {
    match person_id {
        "leo" => TimerState::Tracking,
        "tomas" => TimerState::Tracking,
        "sana" => TimerState::Paused,
        _ => TimerState::Away,
    }
}

fn tracking_label_of(tracking: TimerState) -> &'static str {
    match tracking {
        TimerState::Tracking => "tracking time now",
        TimerState::Paused => "timer paused",
        TimerState::Away => "not tracking",
    }
}

fn row_key_of(entry: &WorkEntry) -> String {
    let person_id = entry.person_id;
    let task_key = entry.task_key;
    format!("{person_id}-{task_key}")
}

fn rows_of(range: Range) -> Vec<WorkRowData> {
    let entries = entries_of(range);
    let longest = longest_of(entries);
    let rows = entries.iter().map(|entry| WorkRowData {
        entry: *entry,
        longest,
    });
    rows.collect()
}

fn bar_style_of(row: WorkRowData) -> Look {
    let share = row.entry.minutes as f64 / row.longest as f64;
    Look::new().scale_x(share as f32)
}

struct TrackingAvatar {
    key: Key,
    person: Person,
    tracking: TimerState,
}

component!(TrackingAvatar);

impl TrackingAvatar {
    #[track_caller]
    pub fn new(person: Person, tracking: TimerState) -> Self {
        Self {
            key: Key::here(),
            person,
            tracking,
        }
    }
}

impl RenderOnce for TrackingAvatar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            person, tracking, ..
        } = self;

        let is_tracking = tracking == TimerState::Tracking;
        let is_paused = tracking == TimerState::Paused;
        div()
            .look(Look::new().relative().flex().flex_shrink_0())
            .child(
                PersonAvatar::new(person)
                    .look(Look::new().size_8().text_xs().line_height(rems(1.0))),
            )
            .when(is_tracking, |parent| {
                parent.child(
                    div().look(badge_tracking_look()).child(
                        PlayIcon::new()
                            .look(Look::new().size_2())
                            .stroke_width(BADGE_STROKE as f32),
                    ),
                )
            })
            .when(is_paused, |parent| {
                parent.child(
                    div().look(badge_paused_look()).child(
                        PauseIcon::new()
                            .look(Look::new().size_2())
                            .stroke_width(BADGE_STROKE as f32),
                    ),
                )
            })
    }
}

struct WorkRow {
    key: Key,
    row: WorkRowData,
    presence: PresenceRow,
    motion: PresenceMotion,
}

component!(WorkRow);

impl WorkRow {
    #[track_caller]
    pub fn new(row: WorkRowData, presence: PresenceRow, motion: PresenceMotion) -> Self {
        Self {
            key: Key::here(),
            row,
            presence,
            motion,
        }
    }
}

impl RenderOnce for WorkRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            row,
            presence,
            motion,
            ..
        } = self;

        let presence = use_row_presence(window, cx, presence, motion);
        let entry = row.entry;
        let person = person_of(entry.person_id);
        let tracking = tracking_of(entry.person_id);
        let tracking_label = tracking_label_of(tracking);
        let last_seen = relative_time_of(entry.last_at);
        let minutes_text = duration_label_of(entry.minutes);
        div()
            .look(cn([Look::new().overflow_hidden(), presence.look()]))
            .child(
                div()
                    .look(Look::new().flex().items_center().gap_3().py_2())
                    .child(TrackingAvatar::new(person, tracking))
                    .child(
                        div()
                            .look(Look::new().min_w_0().flex_1())
                            .child(
                                html::sentence()
                                    .look(
                                        Look::new()
                                            .truncate()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .child(person.name)
                                    .child(
                                        div()
                                            .look(Look::new().sr_only())
                                            .child(format!(", {tracking_label}")),
                                    ),
                            )
                            .child(
                                html::sentence()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .truncate()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(div().look(Look::new().tabular()).child(entry.task_key))
                                    .child(format!(" {} · {last_seen}", entry.task_title)),
                            ),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .w_20()
                                    .flex_shrink_0()
                                    .flex_col()
                                    .items_end()
                                    .gap_1p5(),
                            )
                            .child(
                                RollingCount::new()
                                    .look(
                                        Look::new()
                                            .text_size(px(13.0))
                                            .font_weight(FontWeight::MEDIUM),
                                    )
                                    .value(entry.minutes)
                                    .text(minutes_text),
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
                                    .child(div().look(cn([bar_style_of(row), bar_look()]))),
                            ),
                    ),
            )
            .carried(presence)
    }
}

pub struct Activity04 {
    key: Key,
}

component!(Activity04);
ndekoui_gpui::default_new!(Activity04);

#[allow(dead_code)]
impl Activity04 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for Activity04 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let range = use_signal(window, cx, || Range::Today);
        let current = range();
        let should_reduce_motion = use_prefers_reduced_motion(window, cx);
        let reduce = should_reduce_motion();
        let motion = height_presence_of(reduce);
        let range_value = range_value_of(current);
        let slide = use_layout_slide(window, cx);
        slide.follow(range_value, &ENTER, reduce);
        let rows = rows_of(current);
        let list = use_presence_list(
            window,
            cx,
            &rows,
            |row: &WorkRowData| row_key_of(&row.entry),
            PresenceMode::Sync,
        );
        let work_rows = list.rows();
        let entries = entries_of(current);
        let total = total_of(entries);
        let total_text = duration_label_of(total);
        let total_label = total_label_of(current);
        div()
            .look(Look::new().w_full().max_w(rems(28.0)))
            .role(Role::Region)
            .aria_label("Team activity")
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
                                    .child("Team activity"),
                            )
                            .child(
                                html::inline()
                                    .look(
                                        Look::new()
                                            .text_color(theme().muted_foreground)
                                            .mt_0p5()
                                            .text_xs()
                                            .line_height(rems(1.0)),
                                    )
                                    .child(
                                        RollingCount::new()
                                            .look(
                                                Look::new()
                                                    .text_color(theme().foreground)
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .value(total)
                                            .text(total_text),
                                    )
                                    .child(format!(" {total_label}")),
                            ),
                    )
                    .child(
                        Tabs::new()
                            .value(range_value.to_string())
                            .on_value_change(move |value: String| {
                                if let Some(next) = range_of(&value) {
                                    range.set(next);
                                }
                            })
                            .child(
                                TabsList::new()
                                    .variant(TabsListVariant::Segmented)
                                    .aria_label("Range")
                                    .child(TabsTab::new().value("today").child("Today"))
                                    .child(TabsTab::new().value("week").child("This week")),
                            ),
                    ),
            )
            .child(
                div().look(Look::new().mt_2()).role(Role::List).children(
                    work_rows.into_iter().map(|row| {
                        WorkRow::new(row.item, row.presence, motion).key(row.key.clone())
                    }),
                ),
            )
    }
}

pub mod activity_feed;
pub mod data;
pub mod member_list;
pub mod parts;

use dioxus::prelude::*;
use ndekoui_dioxus::icons::{ChevronRightIcon, SettingsIcon, UserRoundPlusIcon, XIcon};
use ndekoui_dioxus::motion::{
    PresenceMode, PresenceMotion, PresenceRow, Target, Transition, use_presence_list,
    use_row_presence, use_swap,
};
use ndekoui_dioxus::{use_id, use_prefers_reduced_motion};

use crate::components::lib::motion_presets::EASE_OUT_STRONG;
use crate::components::ui::animated_size::{AnimatedSize, AnimatedSizeAs, SizeAxis};
use crate::components::ui::avatar::Avatar;
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::toggle::ToggleSize;
use crate::components::ui::toggle_group::{ToggleGroup, ToggleGroupItem};

use self::activity_feed::ActivityFeed;
use self::data::{
    ACTIVITY, Activity, MEMBERS, Period, Presence, TEAM, WORKSPACE_NAME, figures_of,
    period_label_of,
};
use self::member_list::MemberList;
use self::parts::{SlidingFigure, TeamTile, format_minutes};

const PERIODS: [Period; 2] = [Period::This, Period::Last];

const FACE_COUNT: usize = 4;

const THUMB: &str = "bg-card shadow-[0_1px_2px_rgb(0_0_0/0.08)] hairline-ring ring-foreground/10 dark:bg-foreground/[0.09] dark:ring-foreground/15";

const SURFACE: &str =
    "bg-card hairline-ring ring-border rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

const ARRIVE: Transition = Transition::tween(0.18, EASE_OUT_STRONG);

const LEAVE: Transition = Transition::tween(0.12, EASE_OUT_STRONG);

const BLUR_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        blur: Some(0.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        blur: Some(2.0),
        ..Target::NONE
    },
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const FADE_VARIANTS: PresenceMotion = PresenceMotion {
    initial: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    animate: Target {
        opacity: Some(1.0),
        ..Target::NONE
    },
    exit: Target {
        opacity: Some(0.0),
        ..Target::NONE
    },
    transition: ARRIVE,
    delay: 0.0,
    exit_transition: LEAVE,
    exit_delay: 0.0,
};

const CLEAR_KEY: &str = "clear";

fn blur_of(should_reduce_motion: bool) -> PresenceMotion {
    if should_reduce_motion {
        return FADE_VARIANTS;
    }
    BLUR_VARIANTS
}

fn period_value_of(period: Period) -> &'static str {
    match period {
        Period::This => "this",
        Period::Last => "last",
    }
}

fn period_of(value: &str) -> Option<Period> {
    PERIODS
        .into_iter()
        .find(|period| period_value_of(*period) == value)
}

/// The value and the label of a period's toggle.
fn period_item_of(period: Period) -> (&'static str, &'static str) {
    let value = period_value_of(period);
    let label = period_label_of(period);
    (value, label)
}

fn count_of(value: usize) -> String {
    value.to_string()
}

fn tracking_label_of(count: usize) -> String {
    let total = MEMBERS.len();
    format!("{count} of {total}")
}

fn tracking_count_of() -> usize {
    let tracking = MEMBERS
        .iter()
        .filter(|member| member.presence == Presence::Tracking);
    tracking.count()
}

fn activity_title_of(member_name: Option<&str>) -> String {
    let Some(member_name) = member_name else {
        return "Recent activity".to_string();
    };
    format!("Activity of {member_name}")
}

fn member_name_of(member_id: Option<&str>) -> Option<&'static str> {
    let member_id = member_id?;
    let member = MEMBERS.iter().find(|candidate| candidate.id == member_id)?;
    Some(member.name)
}

fn activity_of(selected_id: Option<&str>) -> Vec<Activity> {
    let Some(selected_id) = selected_id else {
        return ACTIVITY.to_vec();
    };
    let picked = ACTIVITY.iter().filter(|item| item.member_id == selected_id);
    picked.copied().collect()
}

/// A second press on the picked member shows everyone again.
fn toggled_of(current: Option<&'static str>, member_id: &'static str) -> Option<&'static str> {
    if current == Some(member_id) {
        return None;
    }
    Some(member_id)
}

/// The way back to everyone, present while someone is picked.
fn clear_items_of(has_selection: bool) -> Vec<&'static str> {
    if has_selection {
        return vec![CLEAR_KEY];
    }
    Vec::new()
}

/// One figure of the week, sliding as the period changes.
#[component]
fn Figure(label: &'static str, value: usize, format: Callback<usize, String>) -> Element {
    rsx! {
        div { class: "flex min-w-0 flex-col gap-0.5",
            dt { class: "text-muted-foreground text-xs", "{label}" }
            dd { class: "text-lg font-semibold",
                SlidingFigure { value, format }
            }
        }
    }
}

/// The team's name and purpose, its faces and its actions.
#[component]
fn TeamHead() -> Element {
    let rest_count = MEMBERS.len() - FACE_COUNT;
    let faces = &MEMBERS[..FACE_COUNT];
    rsx! {
        div { class: "flex flex-col gap-4 sm:flex-row sm:items-start sm:justify-between",
            div { class: "flex min-w-0 items-start gap-3",
                TeamTile { name: TEAM.name, color: TEAM.color }
                div { class: "min-w-0",
                    h1 { class: "text-lg font-semibold", "{TEAM.name}" }
                    p { class: "text-muted-foreground text-[13px] text-balance", "{TEAM.description}" }
                }
            }
            div { class: "flex shrink-0 items-center gap-3",
                span { class: "flex items-center ps-1.5",
                    for member in faces.iter() {
                        Avatar {
                            key: "{member.id}",
                            class: "ring-background -ms-1.5 size-7 ring-2",
                            seed: member.name,
                        }
                    }
                    span { class: "bg-muted text-muted-foreground ring-background -ms-1.5 inline-flex h-7 min-w-7 items-center justify-center rounded-full px-1 text-[10px] font-medium tabular-nums ring-2",
                        "+{rest_count}"
                    }
                }
                Button { variant: ButtonVariant::Outline, size: ButtonSize::Sm,
                    UserRoundPlusIcon {}
                    "Invite"
                }
                Button {
                    variant: ButtonVariant::Ghost,
                    size: ButtonSize::IconSm,
                    aria_label: "Team settings",
                    class: "text-muted-foreground",
                    SettingsIcon {}
                }
            }
        }
    }
}

/// The figures of the week, with the period they count.
#[component]
fn Figures(period: Signal<Period>) -> Element {
    let mut period = period;
    let current = period();
    let figures = figures_of(current);
    let tracking_count = tracking_count_of();
    let pressed_value = period_value_of(current);
    let pressed_periods = vec![pressed_value.to_string()];
    let period_items = PERIODS.map(period_item_of);
    let change_period = move |values: Vec<String>| {
        let Some(value) = values.first() else {
            return;
        };
        let Some(picked) = period_of(value) else {
            return;
        };
        period.set(picked);
    };
    rsx! {
        section { aria_label: "Figures", class: "flex flex-col gap-3",
            ToggleGroup {
                aria_label: "Period",
                value: pressed_periods,
                on_value_change: change_period,
                travel: true,
                size: ToggleSize::Sm,
                indicator_class: THUMB,
                class: "bg-foreground/[0.05] rounded-lg p-0.5",
                for (value, label) in period_items {
                    ToggleGroupItem {
                        key: "{value}",
                        value,
                        class: "h-6 rounded-md px-2.5 text-xs",
                        "{label}"
                    }
                }
            }
            dl { class: "grid grid-cols-2 gap-x-6 gap-y-4 sm:grid-cols-4",
                Figure {
                    label: "Open tasks",
                    value: figures.open_tasks,
                    format: count_of,
                }
                Figure {
                    label: "Done",
                    value: figures.done_tasks,
                    format: count_of,
                }
                Figure {
                    label: "Tracked",
                    value: figures.tracked_minutes,
                    format: format_minutes,
                }
                Figure {
                    label: "Tracking now",
                    value: tracking_count,
                    format: tracking_label_of,
                }
            }
        }
    }
}

/// The title of the activity, swapping with a blur as the pick changes.
#[component]
fn TitleRow(text: String, presence: PresenceRow, motion: PresenceMotion) -> Element {
    let presence = use_row_presence(presence, motion);
    rsx! {
        span {
            class: "block whitespace-nowrap",
            style: presence.style(),
            "data-ndekoui-pop": presence.pop_id(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            "{text}"
        }
    }
}

/// The way back to everyone's activity, shown while someone is picked.
#[component]
fn ClearRow(
    presence: PresenceRow,
    motion: PresenceMotion,
    selected_id: Signal<Option<&'static str>>,
) -> Element {
    let presence = use_row_presence(presence, motion);
    let mut selected_id = selected_id;
    rsx! {
        span {
            style: presence.style(),
            "data-ndekoui-presence": presence.mark(),
            onmounted: move |event| presence.on_mounted(event),
            Button {
                variant: ButtonVariant::Ghost,
                size: ButtonSize::Sm,
                onclick: move |_| selected_id.set(None),
                class: "text-muted-foreground",
                XIcon {}
                "Show everyone"
            }
        }
    }
}

/// The activity of the team, or of the member picked.
#[component]
fn ActivityPanel(selected_id: Signal<Option<&'static str>>) -> Element {
    let should_reduce_motion = use_prefers_reduced_motion();
    let picked = selected_id();
    let selected_name = member_name_of(picked);
    let has_selection = selected_name.is_some();
    let activity_title = activity_title_of(selected_name);
    let activity = activity_of(picked);
    let clear_items = clear_items_of(has_selection);
    let motion = blur_of(should_reduce_motion());
    let titles = use_swap(&activity_title, String::clone);
    let title_rows = titles.rows();
    let clears = use_presence_list(
        &clear_items,
        |item: &&'static str| *item,
        PresenceMode::Sync,
    );
    let clear_rows = clears.rows();
    rsx! {
        section { aria_label: "Activity", class: SURFACE,
            div { class: "flex min-h-12 items-center justify-between gap-3 px-4 pt-2",
                h2 { class: "text-sm font-medium",
                    AnimatedSize { axis: SizeAxis::Width, r#as: AnimatedSizeAs::Span,
                        for row in title_rows {
                            TitleRow {
                                key: "{row.key}",
                                text: row.item,
                                presence: row.presence,
                                motion,
                            }
                        }
                    }
                }
                for row in clear_rows {
                    ClearRow {
                        key: "{row.key}",
                        presence: row.presence,
                        motion,
                        selected_id,
                    }
                }
            }
            div { class: "px-4 pt-2 pb-2",
                ActivityFeed { activity }
            }
        }
    }
}

/// A team's page: its figures for the week, its members with the time they
/// tracked, and what they did lately, for everyone or for the member
/// picked.
#[component]
pub fn Team04() -> Element {
    let members_title_id = use_id();
    let period = use_signal(|| Period::This);
    let mut selected_id = use_signal(|| None::<&'static str>);
    let toggle_member = move |member_id: &'static str| {
        let current = selected_id();
        selected_id.set(toggled_of(current, member_id));
    };
    rsx! {
        div { class: "bg-background text-foreground flex min-h-svh w-full flex-col",
            header { class: "hairline-b border-border flex h-11 shrink-0 items-center gap-3 px-3 sm:px-5",
                nav {
                    aria_label: "Breadcrumb",
                    class: "flex min-w-0 items-center gap-1.5 text-[13px]",
                    span { class: "text-muted-foreground", "{WORKSPACE_NAME}" }
                    ChevronRightIcon { class: "text-muted-foreground size-3.5" }
                    span { class: "text-muted-foreground", "Teams" }
                    ChevronRightIcon { class: "text-muted-foreground size-3.5" }
                    span { class: "truncate font-medium", "{TEAM.name}" }
                }
            }
            main { class: "mx-auto flex w-full max-w-6xl flex-col gap-6 px-4 py-6 md:px-6",
                TeamHead {}
                Figures { period }
                div { class: "grid gap-6 lg:grid-cols-[minmax(0,1.5fr)_minmax(0,1fr)]",
                    section { aria_labelledby: "{members_title_id}", class: SURFACE,
                        div { class: "flex items-baseline justify-between gap-3 px-4 pt-4 pb-2",
                            h2 {
                                id: "{members_title_id}",
                                class: "text-sm font-medium",
                                "Members"
                            }
                            p { class: "text-muted-foreground text-xs",
                                "Pick someone to see their activity"
                            }
                        }
                        div { class: "px-1.5 pb-1.5",
                            MemberList {
                                members: MEMBERS,
                                period: period(),
                                selected_id: selected_id(),
                                on_toggle: toggle_member,
                            }
                        }
                    }
                    ActivityPanel { selected_id }
                }
            }
        }
    }
}

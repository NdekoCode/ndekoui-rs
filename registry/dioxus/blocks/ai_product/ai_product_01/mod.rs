pub mod data;
pub mod day_chart;
pub mod limit_rows;
pub mod session;
pub mod usage_bar;

use dioxus::prelude::*;
use ndekoui_dioxus::cn;
use ndekoui_dioxus::icons::GaugeIcon;

use crate::components::core::motion_number::MotionNumber;
use crate::components::hooks::use_kept_height::use_kept_height;
use crate::components::hooks::use_session::{SessionConfig, use_session};
use crate::components::lib::demonstration::{pressed_quiet_of, spoken_unless};
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::button::{Button, ButtonSize, ButtonVariant};
use crate::components::ui::chat_motion::{Fold, Swap};
use crate::components::ui::company_mark::{CompanyMark, CompanyMarkSize};
use crate::components::ui::live_region::LiveRegion;
use crate::components::ui::replay_button::ReplayButton;
use crate::components::ui::tabs::{Tabs, TabsList, TabsListVariant, TabsTab};

use self::data::{
    PERIODS, PeriodId, WORKSPACE, is_near_limit, percent_of, period_of, share_of, upgrade_line_of,
    usage_of, used_of,
};
use self::day_chart::DayChart;
use self::limit_rows::LimitRows;
use self::session::{LOOP_AFTER_MS, UsageAction, initial, reducer, resting, script};
use self::usage_bar::{ModelLegend, UsageBar};

const SURFACE: &str = "bg-card hairline-ring ring-border dark:bg-foreground/[0.03] rounded-xl shadow-[0_1px_2px_rgb(0_0_0/0.04)]";

#[derive(Clone, Copy, PartialEq)]
struct Standing {
    variant: BadgeVariant,
    label: &'static str,
}

const NEAR_LIMIT: Standing = Standing {
    variant: BadgeVariant::Warning,
    label: "Near the limit",
};

const WITHIN_PLAN: Standing = Standing {
    variant: BadgeVariant::Success,
    label: "Within the plan",
};

fn standing_of(is_near: bool) -> Standing {
    if is_near {
        return NEAR_LIMIT;
    }
    WITHIN_PLAN
}

fn period_by_key(value: &str) -> Option<PeriodId> {
    let found = PERIODS.iter().find(|candidate| candidate.id.key() == value);
    let period = found?;
    Some(period.id)
}

fn tab_class_of(is_pressed: bool) -> String {
    cn(&[
        "text-xs transition-[color,background-color,scale]",
        pressed_quiet_of(is_pressed),
    ])
}

/// A workspace's usage page: the credits used in the period against the
/// limit, split by model, with a notice to upgrade near the limit, the
/// credits over time and the plan's other limits. The demonstration walks
/// the three periods.
#[component]
pub fn AiProduct01() -> Element {
    let session = use_session(SessionConfig::new(
        reducer,
        initial(),
        resting(),
        script(),
        LOOP_AFTER_MS,
    ));
    let kept = use_kept_height();
    let state = session.state();
    let pressed = session.pressed();
    let is_autoplaying = session.is_autoplaying();
    let period = state.period;
    let has_changed = state.has_changed;
    let usage = usage_of(period);
    let used = used_of(&usage);
    let share = share_of(f64::from(used), f64::from(usage.limit));
    let is_near = is_near_limit(share);
    let standing = standing_of(is_near);
    let shown = period_of(period);
    let has_upgrade = usage.upgrade.is_some();
    let upgrade_line = upgrade_line_of(&usage);
    let message = spoken_unless(is_autoplaying, &state.spoken);
    let can_replay = session.is_finished() && !is_autoplaying;
    let caption = format!("{}, illustrative", shown.chart_title);
    let pick_period = move |value: String| {
        let Some(picked) = period_by_key(&value) else {
            return;
        };
        session.act(UsageAction::PeriodPicked(picked));
    };
    rsx! {
        div {
            "data-ndekoui-autoplay": session.mark(),
            "data-ndekoui-kept-height": kept.mark(),
            onmounted: move |event| {
                session.on_mounted(event.clone());
                kept.on_mounted(event);
            },
            class: "bg-background text-foreground @container min-h-[46rem] w-full @3xl:min-h-[40rem]",
            div { class: "mx-auto flex max-w-4xl flex-col gap-5 px-4 py-8 @2xl:px-6 @2xl:py-12",
                header { class: "flex flex-wrap items-center justify-between gap-x-4 gap-y-3",
                    div { class: "flex min-w-0 items-center gap-2.5",
                        CompanyMark { seed: WORKSPACE.name, size: CompanyMarkSize::Lg }
                        div { class: "flex min-w-0 flex-col",
                            h2 { class: "truncate text-sm font-medium", "Usage and limits" }
                            p { class: "text-muted-foreground flex items-center gap-1.5 text-xs",
                                "{WORKSPACE.name}, {WORKSPACE.plan}"
                                Badge { variant: BadgeVariant::Secondary, "Illustrative" }
                            }
                        }
                    }
                    div { class: "flex items-center gap-2",
                        ReplayButton {
                            is_shown: can_replay,
                            on_replay: move |_| session.restart(),
                            label: "Replay",
                        }
                        Tabs {
                            value: "{period.key()}",
                            on_value_change: pick_period,
                            TabsList {
                                variant: TabsListVariant::Segmented,
                                aria_label: "Period",
                                for candidate in PERIODS {
                                    TabsTab {
                                        key: "{candidate.label}",
                                        value: candidate.id.key(),
                                        class: tab_class_of(pressed == Some(candidate.id.press())),
                                        "{candidate.label}"
                                    }
                                }
                            }
                        }
                    }
                }
                section {
                    aria_label: "Credits used",
                    class: cn(&[SURFACE, "flex flex-col gap-5 p-5 @2xl:p-6"]),
                    div { class: "flex flex-wrap items-end justify-between gap-x-4 gap-y-2",
                        div { class: "flex flex-col gap-1",
                            p { class: "text-muted-foreground flex items-center gap-1.5 text-[13px] font-medium",
                                GaugeIcon { class: "size-4" }
                                "Credits used {shown.spoken}"
                            }
                            p { class: "flex items-baseline gap-2",
                                MotionNumber {
                                    value: f64::from(used),
                                    class: "text-3xl font-semibold @2xl:text-4xl",
                                }
                                span { class: "text-muted-foreground flex items-baseline gap-1 text-[13px]",
                                    "of"
                                    MotionNumber { value: f64::from(usage.limit) }
                                }
                            }
                        }
                        div { class: "flex items-center gap-2",
                            span { class: "flex items-baseline text-[13px] tabular-nums",
                                MotionNumber { value: percent_of(share), suffix: "%" }
                            }
                            Swap { swap_key: standing.label,
                                Badge { variant: standing.variant, "{standing.label}" }
                            }
                        }
                    }
                    UsageBar {
                        period_id: period,
                        limit: usage.limit,
                        used,
                        by_model: usage.by_model,
                        has_changed,
                    }
                    ModelLegend { by_model: usage.by_model }
                    Fold { open: has_upgrade,
                        div { class: "bg-foreground/[0.04] flex flex-wrap items-center justify-between gap-x-4 gap-y-2 rounded-lg p-3",
                            p { class: "min-w-0 flex-1 text-[13px] text-pretty", "{upgrade_line}" }
                            Button {
                                r#type: "button",
                                size: ButtonSize::Sm,
                                variant: ButtonVariant::Outline,
                                "Compare plans"
                            }
                        }
                    }
                }
                div { class: "grid gap-5 @3xl:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)]",
                    section {
                        aria_label: shown.chart_title,
                        class: cn(&[SURFACE, "flex flex-col gap-4 p-5 @2xl:p-6"]),
                        h3 { class: "text-sm font-medium",
                            Swap { swap_key: shown.chart_title, "{shown.chart_title}" }
                        }
                        DayChart {
                            period_id: period,
                            values: usage.chart,
                            labels: shown.chart_labels,
                            caption,
                            has_changed,
                        }
                    }
                    section {
                        aria_label: "Plan limits",
                        class: cn(&[SURFACE, "flex flex-col gap-4 p-5 @2xl:p-6"]),
                        h3 { class: "text-sm font-medium", "Plan limits" }
                        LimitRows {}
                    }
                }
            }
            LiveRegion { message }
        }
    }
}

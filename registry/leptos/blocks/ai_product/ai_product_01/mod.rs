pub mod data;
pub mod day_chart;
pub mod limit_rows;
pub mod session;
pub mod usage_bar;

use leptos::prelude::*;
use ndekoui_leptos::cn;
use ndekoui_leptos::icons::GaugeIcon;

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
    PERIODS, Period, PeriodId, WORKSPACE, is_near_limit, percent_of, period_of, share_of,
    upgrade_line_of, usage_of, used_of,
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
pub fn AiProduct01() -> impl IntoView {
    let config = SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS);
    let session = use_session::<leptos::html::Div, _, _>(config);
    use_kept_height(session.node_ref);
    let state = session.state;
    let act = session.act;
    let pressed = session.pressed;
    let is_autoplaying = session.is_autoplaying;
    let is_finished = session.is_finished;
    let period = Memo::new(move |_| state.with(|current| current.period));
    let has_changed = Signal::derive(move || state.with(|current| current.has_changed));
    let usage = Memo::new(move |_| usage_of(period.get()));
    let used = Signal::derive(move || used_of(&usage.get()));
    let limit = Signal::derive(move || usage.get().limit);
    let by_model = Signal::derive(move || usage.get().by_model);
    let share = move || {
        let used_value = f64::from(used.get());
        let limit_value = f64::from(limit.get());
        share_of(used_value, limit_value)
    };
    let standing = Signal::derive(move || standing_of(is_near_limit(share())));
    let shown = Memo::new(move |_| period_of(period.get()));
    let has_upgrade = Signal::derive(move || usage.get().upgrade.is_some());
    let upgrade_line = move || upgrade_line_of(&usage.get());
    let message = Signal::derive(move || {
        let spoken = state.with(|current| current.spoken.clone());
        let said = spoken_unless(is_autoplaying.get(), &spoken);
        said.to_string()
    });
    let can_replay = Signal::derive(move || {
        let has_finished = is_finished.get();
        let is_demonstrating = is_autoplaying.get();
        has_finished && !is_demonstrating
    });
    let period_value = Signal::derive(move || period.get().key().to_string());
    let pick_period = Callback::new(move |value: String| {
        let Some(picked) = period_by_key(&value) else {
            return;
        };
        act.run(UsageAction::PeriodPicked(picked));
    });
    let used_value = Signal::derive(move || f64::from(used.get()));
    let limit_value = Signal::derive(move || f64::from(limit.get()));
    let percent = Signal::derive(move || percent_of(share()));
    let standing_key = Signal::derive(move || standing.get().label.to_string());
    let standing_badge = move || {
        let current = standing.get();
        view! { <Badge variant=current.variant>{current.label}</Badge> }
    };
    let chart_title = Signal::derive(move || shown.get().chart_title.to_string());
    let tab_of = move |candidate: &Period| {
        let candidate = *candidate;
        let press = candidate.id.press();
        let class = Signal::derive(move || tab_class_of(pressed.get() == Some(press)));
        view! {
            <TabsTab value=candidate.id.key() class=class>
                {candidate.label}
            </TabsTab>
        }
    };
    // Each period draws a new chart, as React keys its bars by period, and
    // the chart reads once whether its bars rise.
    let chart = move || {
        let current = shown.get();
        let figures = usage.get();
        let caption = format!("{}, illustrative", current.chart_title);
        view! {
            <DayChart
                values=figures.chart
                labels=current.chart_labels
                caption=caption
                has_changed=has_changed.get_untracked()
            />
        }
    };
    view! {
        <div
            node_ref=session.node_ref
            class="bg-background text-foreground @container min-h-[46rem] w-full @3xl:min-h-[40rem]"
        >
            <div class="mx-auto flex max-w-4xl flex-col gap-5 px-4 py-8 @2xl:px-6 @2xl:py-12">
                <header class="flex flex-wrap items-center justify-between gap-x-4 gap-y-3">
                    <div class="flex min-w-0 items-center gap-2.5">
                        <CompanyMark seed=WORKSPACE.name size=CompanyMarkSize::Lg />
                        <div class="flex min-w-0 flex-col">
                            <h2 class="truncate text-sm font-medium">"Usage and limits"</h2>
                            <p class="text-muted-foreground flex items-center gap-1.5 text-xs">
                                {WORKSPACE.name}
                                ", "
                                {WORKSPACE.plan}
                                <Badge variant=BadgeVariant::Secondary>"Illustrative"</Badge>
                            </p>
                        </div>
                    </div>
                    <div class="flex items-center gap-2">
                        <ReplayButton is_shown=can_replay on_replay=session.restart label="Replay" />
                        <Tabs value=period_value on_value_change=pick_period>
                            <TabsList
                                variant=TabsListVariant::Segmented
                                attr:aria-label="Period"
                            >
                                {PERIODS.iter().map(tab_of).collect_view()}
                            </TabsList>
                        </Tabs>
                    </div>
                </header>
                <section
                    aria-label="Credits used"
                    class=cn(&[SURFACE, "flex flex-col gap-5 p-5 @2xl:p-6"])
                >
                    <div class="flex flex-wrap items-end justify-between gap-x-4 gap-y-2">
                        <div class="flex flex-col gap-1">
                            <p class="text-muted-foreground flex items-center gap-1.5 text-[13px] font-medium">
                                <GaugeIcon class="size-4" />
                                "Credits used "
                                {move || shown.get().spoken}
                            </p>
                            <p class="flex items-baseline gap-2">
                                <MotionNumber
                                    value=used_value
                                    class="text-3xl font-semibold @2xl:text-4xl"
                                />
                                <span class="text-muted-foreground flex items-baseline gap-1 text-[13px]">
                                    "of"
                                    <MotionNumber value=limit_value />
                                </span>
                            </p>
                        </div>
                        <div class="flex items-center gap-2">
                            <span class="flex items-baseline text-[13px] tabular-nums">
                                <MotionNumber value=percent suffix="%" />
                            </span>
                            <Swap swap_key=standing_key>{standing_badge}</Swap>
                        </div>
                    </div>
                    <UsageBar
                        period_id=period
                        limit=limit
                        used=used
                        by_model=by_model
                        has_changed=has_changed
                    />
                    <ModelLegend by_model=by_model />
                    <Fold open=has_upgrade>
                        <div class="bg-foreground/[0.04] flex flex-wrap items-center justify-between gap-x-4 gap-y-2 rounded-lg p-3">
                            <p class="min-w-0 flex-1 text-[13px] text-pretty">{upgrade_line}</p>
                            <Button r#type="button" size=ButtonSize::Sm variant=ButtonVariant::Outline>
                                "Compare plans"
                            </Button>
                        </div>
                    </Fold>
                </section>
                <div class="grid gap-5 @3xl:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)]">
                    <section
                        aria-label=move || shown.get().chart_title
                        class=cn(&[SURFACE, "flex flex-col gap-4 p-5 @2xl:p-6"])
                    >
                        <h3 class="text-sm font-medium">
                            <Swap swap_key=chart_title>{move || shown.get().chart_title}</Swap>
                        </h3>
                        {chart}
                    </section>
                    <section
                        aria-label="Plan limits"
                        class=cn(&[SURFACE, "flex flex-col gap-4 p-5 @2xl:p-6"])
                    >
                        <h3 class="text-sm font-medium">"Plan limits"</h3>
                        <LimitRows />
                    </section>
                </div>
            </div>
            <LiveRegion message=message />
        </div>
    }
}

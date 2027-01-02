pub mod data;
pub mod day_chart;
pub mod limit_rows;
pub mod session;
pub mod usage_bar;

use gpui::Role;
use ndekoui_gpui::icons::GaugeIcon;
use ndekoui_gpui::prelude::*;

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

fn surface_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .rounded(theme().radius_xl)
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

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

fn tab_look_of(is_pressed: bool) -> Look {
    cn([
        Look::new().text_xs().line_height(rems(1.0)).transition(
            Moves::COLORS | Moves::MOVE,
            150,
            Curve::Default,
        ),
        pressed_quiet_of(is_pressed),
    ])
}

pub struct AiProduct01 {
    key: Key,
}

component!(AiProduct01);
ndekoui_gpui::default_new!(AiProduct01);

#[allow(dead_code)]
impl AiProduct01 {
    #[track_caller]
    pub fn new() -> Self {
        Self { key: Key::here() }
    }
}

impl RenderOnce for AiProduct01 {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let session = use_session(
            window,
            cx,
            SessionConfig::new(reducer, initial(), resting(), script(), LOOP_AFTER_MS),
        );
        let kept = use_kept_height(window, cx);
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
        div()
            .look(cn([
                Look::new().min_h(kept.min_height()),
                Look::new()
                    .bg(theme().background)
                    .text_color(theme().foreground)
                    .container()
                    .min_h(rems(46.0))
                    .w_full()
                    .at_container(px(768.0), |look| look.min_h(rems(40.0))),
            ]))
            .child(
                div()
                    .look(
                        Look::new()
                            .mx_auto()
                            .flex()
                            .max_w(rems(56.0))
                            .flex_col()
                            .gap_5()
                            .px_4()
                            .py_8()
                            .at_container(px(672.0), |look| look.px_6().py_12()),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .flex()
                                    .flex_wrap()
                                    .items_center()
                                    .justify_between()
                                    .gap_x_4()
                                    .gap_y_3(),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().min_w_0().items_center().gap_2p5())
                                    .child(
                                        CompanyMark::new()
                                            .seed(WORKSPACE.name)
                                            .size(CompanyMarkSize::Lg),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().min_w_0().flex_col())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .truncate()
                                                            .text_sm()
                                                            .line_height(rems(1.25))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child("Usage and limits"),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .flex()
                                                            .items_center()
                                                            .gap_1p5()
                                                            .text_xs()
                                                            .line_height(rems(1.0)),
                                                    )
                                                    .child(format!(
                                                        "{}, {}",
                                                        WORKSPACE.name, WORKSPACE.plan
                                                    ))
                                                    .child(
                                                        Badge::new()
                                                            .variant(BadgeVariant::Secondary)
                                                            .child("Illustrative"),
                                                    ),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .look(Look::new().flex().items_center().gap_2())
                                    .child(
                                        ReplayButton::new()
                                            .is_shown(can_replay)
                                            .on_replay(move |_| session.restart())
                                            .label("Replay"),
                                    )
                                    .child(
                                        Tabs::new()
                                            .value(period.key())
                                            .on_value_change(pick_period)
                                            .child(
                                                TabsList::new()
                                                    .variant(TabsListVariant::Segmented)
                                                    .aria_label("Period")
                                                    .children(PERIODS.into_iter().map(
                                                        |candidate| {
                                                            TabsTab::new()
                                                                .key(candidate.label)
                                                                .look(tab_look_of(
                                                                    pressed
                                                                        == Some(
                                                                            candidate.id.press(),
                                                                        ),
                                                                ))
                                                                .value(candidate.id.key())
                                                                .child(candidate.label)
                                                        },
                                                    )),
                                            ),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .look(cn([
                                surface_look(),
                                Look::new()
                                    .flex()
                                    .flex_col()
                                    .gap_5()
                                    .p_5()
                                    .at_container(px(672.0), |look| look.p_6()),
                            ]))
                            .role(Role::Region)
                            .aria_label("Credits used")
                            .child(
                                div()
                                    .look(
                                        Look::new()
                                            .flex()
                                            .flex_wrap()
                                            .items_end()
                                            .justify_between()
                                            .gap_x_4()
                                            .gap_y_2(),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().flex_col().gap_1())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .text_color(theme().muted_foreground)
                                                            .flex()
                                                            .items_center()
                                                            .gap_1p5()
                                                            .text_size(px(13.0))
                                                            .font_weight(FontWeight::MEDIUM),
                                                    )
                                                    .child(
                                                        GaugeIcon::new().look(Look::new().size_4()),
                                                    )
                                                    .child(format!(
                                                        "Credits used {}",
                                                        shown.spoken
                                                    )),
                                            )
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new().flex().items_baseline().gap_2(),
                                                    )
                                                    .child(
                                                        MotionNumber::new()
                                                            .look(
                                                                Look::new()
                                                                    .text_3xl()
                                                                    .line_height(rems(2.25))
                                                                    .font_weight(
                                                                        FontWeight::SEMIBOLD,
                                                                    )
                                                                    .at_container(
                                                                        px(672.0),
                                                                        |look| {
                                                                            look.text_size(rems(
                                                                                2.25,
                                                                            ))
                                                                            .line_height(rems(2.5))
                                                                        },
                                                                    ),
                                                            )
                                                            .value(f64::from(used)),
                                                    )
                                                    .child(
                                                        div()
                                                            .look(
                                                                Look::new()
                                                                    .text_color(
                                                                        theme().muted_foreground,
                                                                    )
                                                                    .flex()
                                                                    .items_baseline()
                                                                    .gap_1()
                                                                    .text_size(px(13.0)),
                                                            )
                                                            .child("of")
                                                            .child(
                                                                MotionNumber::new()
                                                                    .value(f64::from(usage.limit)),
                                                            ),
                                                    ),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .look(Look::new().flex().items_center().gap_2())
                                            .child(
                                                div()
                                                    .look(
                                                        Look::new()
                                                            .flex()
                                                            .items_baseline()
                                                            .text_size(px(13.0))
                                                            .tabular(),
                                                    )
                                                    .child(
                                                        MotionNumber::new()
                                                            .value(percent_of(share))
                                                            .suffix("%"),
                                                    ),
                                            )
                                            .child(Swap::new().swap_key(standing.label).content(
                                                move || {
                                                    Badge::new()
                                                        .variant(standing.variant)
                                                        .child(standing.label)
                                                },
                                            )),
                                    ),
                            )
                            .child(
                                UsageBar::new(period, usage.by_model)
                                    .limit(usage.limit)
                                    .used(used)
                                    .has_changed(has_changed),
                            )
                            .child(ModelLegend::new(usage.by_model))
                            .child(
                                Fold::new().open(has_upgrade).child(
                                    div()
                                        .look(
                                            Look::new()
                                                .bg(theme().foreground.opacity(0.04))
                                                .flex()
                                                .flex_wrap()
                                                .items_center()
                                                .justify_between()
                                                .gap_x_4()
                                                .gap_y_2()
                                                .rounded(theme().radius_lg)
                                                .p_3(),
                                        )
                                        .child(
                                            div()
                                                .look(
                                                    Look::new()
                                                        .min_w_0()
                                                        .flex_1()
                                                        .text_size(px(13.0)),
                                                )
                                                .child(upgrade_line),
                                        )
                                        .child(
                                            Button::new()
                                                .r#type("button")
                                                .size(ButtonSize::Sm)
                                                .variant(ButtonVariant::Outline)
                                                .child("Compare plans"),
                                        ),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .look(Look::new().grid().gap_5().at_container(px(768.0), |look| {
                                look.grid_columns(&[Track::Fr(1.3), Track::Fr(1.0)])
                            }))
                            .child(
                                div()
                                    .look(cn([
                                        surface_look(),
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_4()
                                            .p_5()
                                            .at_container(px(672.0), |look| look.p_6()),
                                    ]))
                                    .role(Role::Region)
                                    .aria_label(shown.chart_title)
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child(
                                                Swap::new().swap_key(shown.chart_title).content({
                                                    let shown = shown.clone();
                                                    move || shown.chart_title
                                                }),
                                            ),
                                    )
                                    .child(
                                        DayChart::new(period, usage.chart, shown.chart_labels)
                                            .caption(caption)
                                            .has_changed(has_changed),
                                    ),
                            )
                            .child(
                                div()
                                    .look(cn([
                                        surface_look(),
                                        Look::new()
                                            .flex()
                                            .flex_col()
                                            .gap_4()
                                            .p_5()
                                            .at_container(px(672.0), |look| look.p_6()),
                                    ]))
                                    .role(Role::Region)
                                    .aria_label("Plan limits")
                                    .child(
                                        div()
                                            .look(
                                                Look::new()
                                                    .text_sm()
                                                    .line_height(rems(1.25))
                                                    .font_weight(FontWeight::MEDIUM),
                                            )
                                            .child("Plan limits"),
                                    )
                                    .child(LimitRows::new()),
                            ),
                    ),
            )
            .child(LiveRegion::new().message(message.to_string()))
            .child(session.probe())
            .child(kept.probe())
    }
}

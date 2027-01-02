use gpui::{Empty, Role};
use ndekoui_gpui::icons::{TrendingDownIcon, TrendingUpIcon};
use ndekoui_gpui::prelude::*;

use crate::components::core::motion_number::MotionNumber;
use crate::components::ui::badge::{Badge, BadgeVariant};
use crate::components::ui::chat_motion::Swap;
use crate::components::ui::morph_button::MorphState;

use super::data::{CANDIDATE, CASE_COUNT, PRODUCTION, Target};
use super::session::{EvalState, PassRate, RunPhase, candidate_rate_of, production_rate};

fn card_look() -> Look {
    Look::new()
        .bg(theme().card)
        .ring(theme().hairline, theme().border)
        .flex()
        .min_w_0()
        .flex_col()
        .gap_2()
        .rounded(theme().radius_xl)
        .p_4()
        .shadow_css(&[BoxShadow::new(px(0.0), px(1.0), black().opacity(0.04)).blur_radius(px(2.0))])
        .dark(|look| look.bg(theme().foreground.opacity(0.03)))
}

fn muted_look() -> Look {
    Look::new().text_color(theme().muted_foreground)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Trend {
    Up,
    Down,
    Level,
}

#[derive(Clone, Debug)]
struct Change {
    text: String,
    tone: fn() -> Look,
    trend: Trend,
}

fn points_of(count: u64) -> String {
    if count == 1 {
        return "1 point".to_string();
    }
    format!("{count} points")
}

fn change_of(candidate: PassRate) -> Change {
    let production = production_rate();
    let candidate_percent = i64::from(candidate.percent);
    let production_percent = i64::from(production.percent);
    let difference = candidate_percent - production_percent;
    let distance = difference.unsigned_abs();
    let points = points_of(distance);
    if difference < 0 {
        return Change {
            text: format!("{points} under production"),
            tone: || Look::new().text_color(theme().warning_foreground),
            trend: Trend::Down,
        };
    }
    if difference > 0 {
        return Change {
            text: format!("{points} above production"),
            tone: || Look::new().text_color(theme().success_foreground),
            trend: Trend::Up,
        };
    }
    Change {
        text: "Level with production".to_string(),
        tone: muted_look,
        trend: Trend::Level,
    }
}

fn candidate_note_of(state: &EvalState, rate: PassRate) -> Change {
    if state.phase == RunPhase::Idle {
        return Change {
            text: "Not compared with production yet".to_string(),
            tone: muted_look,
            trend: Trend::Level,
        };
    }
    if state.phase == RunPhase::Running {
        return Change {
            text: format!("{} of {CASE_COUNT} cases run", state.landed),
            tone: muted_look,
            trend: Trend::Level,
        };
    }
    change_of(rate)
}

fn note_key_of(state: &EvalState, note: &Change) -> String {
    if state.phase == RunPhase::Running {
        return "running".to_string();
    }
    note.text.clone()
}

fn production_note_of(is_replaced: bool) -> &'static str {
    if is_replaced {
        return "Kept for a rollback";
    }
    "Answers every conversation today"
}

fn badge_word_of(is_live: bool, resting_word: &'static str) -> &'static str {
    if is_live {
        return "Live";
    }
    resting_word
}

fn badge_variant_of(is_live: bool) -> BadgeVariant {
    if is_live {
        return BadgeVariant::Success;
    }
    BadgeVariant::Secondary
}

fn fill_of(percent: u32) -> Look {
    let whole = f64::from(percent);
    let share = whole / 100.0;
    Look::new().scale_x(share as f32)
}

fn shown_rate_of(landed: usize, rate: PassRate) -> Option<PassRate> {
    if landed == 0 {
        return None;
    }
    Some(rate)
}

fn percent_of(rate: Option<PassRate>) -> u32 {
    let Some(rate) = rate else {
        return 0;
    };
    rate.percent
}

fn passed_line_of(rate: Option<PassRate>) -> String {
    let Some(rate) = rate else {
        return String::new();
    };
    format!("{} of {} passed", rate.passed, rate.total)
}

fn trend_glyph_of(trend: Trend) -> AnyElement {
    match trend {
        Trend::Up => TrendingUpIcon::new()
            .look(Look::new().size_3p5().flex_shrink_0())
            .into_any_element(),
        Trend::Down => TrendingDownIcon::new()
            .look(Look::new().size_3p5().flex_shrink_0())
            .into_any_element(),
        Trend::Level => Empty.into_any_element(),
    }
}

struct VersionCard {
    key: Key,
    target: Target,
    rate: Option<PassRate>,
    badge_word: &'static str,
    is_live: bool,
    children: Vec<AnyElement>,
}

component!(VersionCard);

impl VersionCard {
    #[track_caller]
    pub fn new(target: Target) -> Self {
        Self {
            key: Key::here(),
            target,
            rate: None,
            badge_word: "",
            is_live: false,
            children: Vec::new(),
        }
    }

    pub fn rate(mut self, rate: Option<PassRate>) -> Self {
        self.rate = rate;
        self
    }

    pub fn badge_word(mut self, badge_word: &'static str) -> Self {
        self.badge_word = badge_word;
        self
    }

    pub fn is_live(mut self, is_live: bool) -> Self {
        self.is_live = is_live;
        self
    }
}

impl ParentElement for VersionCard {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for VersionCard {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self {
            target,
            rate,
            badge_word,
            is_live,
            children,
            ..
        } = self;

        let percent = percent_of(rate);
        let percent_value = f64::from(percent);
        let has_rate = rate.is_some();
        let passed_line = passed_line_of(rate);
        let badge_variant = badge_variant_of(is_live);
        let fill_style = fill_of(percent);
        let progress_label = format!("{} pass rate", target.label);

        div()
            .look(card_look())
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x_2()
                            .gap_y_1(),
                    )
                    .child(
                        div()
                            .look(
                                Look::new()
                                    .text_size(px(13.0))
                                    .font_weight(FontWeight::MEDIUM),
                            )
                            .child(target.label),
                    )
                    .child(
                        div()
                            .look(cn([
                                Look::new().font_family(MONO),
                                Look::new()
                                    .text_color(theme().muted_foreground)
                                    .font_family(MONO)
                                    .text_xs()
                                    .line_height(rems(1.0)),
                            ]))
                            .child(target.version),
                    )
                    .child(
                        Badge::new()
                            .look(Look::new().ml_auto().transition(
                                Moves::COLORS,
                                300,
                                Curve::Default,
                            ))
                            .variant(badge_variant)
                            .child(Swap::new().swap_key(badge_word).content(move || badge_word)),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_9()
                            .flex_wrap()
                            .items_baseline()
                            .gap_x_2(),
                    )
                    .when(has_rate, |parent| {
                        parent
                            .child(
                                MotionNumber::new()
                                    .look(
                                        Look::new()
                                            .text_size(px(28.0))
                                            .line_height(rems(2.25))
                                            .font_weight(FontWeight::SEMIBOLD),
                                    )
                                    .value(percent_value)
                                    .suffix("%"),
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
                                    .child(passed_line),
                            )
                    })
                    .when(!has_rate, |parent| {
                        parent.child(
                            div()
                                .look(
                                    Look::new()
                                        .text_color(theme().muted_foreground)
                                        .text_xl()
                                        .line_height(rems(2.25))
                                        .font_weight(FontWeight::MEDIUM),
                                )
                                .child("Not run yet"),
                        )
                    }),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .bg(theme().foreground.opacity(0.06))
                            .h_1p5()
                            .overflow_hidden()
                            .rounded_full(),
                    )
                    .role(Role::ProgressIndicator)
                    .aria_label(progress_label)
                    .aria_min_numeric_value(0f64)
                    .aria_max_numeric_value(100f64)
                    .aria_numeric_value((percent) as f64)
                    .child(
                        div().look(cn([
                            fill_style,
                            Look::new()
                                .bg(theme().success)
                                .h_full()
                                .origin(0.0, 0.5)
                                .rounded_full()
                                .transition(Moves::MOVE, 500, Curve::OutStrong),
                        ])),
                    ),
            )
            .child(
                div()
                    .look(
                        Look::new()
                            .flex()
                            .min_h_5()
                            .items_center()
                            .text_xs()
                            .line_height(rems(1.0)),
                    )
                    .children(children),
            )
    }
}

pub struct Versions {
    key: Key,
    state: EvalState,
}

component!(Versions);

#[allow(dead_code)]
impl Versions {
    #[track_caller]
    pub fn new(state: EvalState) -> Self {
        Self {
            key: Key::here(),
            state,
        }
    }
}

impl RenderOnce for Versions {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { state, .. } = self;

        let is_shipped = state.ship == MorphState::Done;
        let is_production_live = !is_shipped;
        let landed_rate = candidate_rate_of(&state);
        let candidate_rate = shown_rate_of(state.landed, landed_rate);
        let candidate_note = candidate_note_of(&state, landed_rate);
        let candidate_key = note_key_of(&state, &candidate_note);
        let own_candidate_look = cn([
            Look::new()
                .tabular()
                .transition(Moves::COLORS, 200, Curve::Default),
            (candidate_note.tone)(),
        ]);
        let production_note = production_note_of(is_shipped);
        let production_badge = badge_word_of(is_production_live, "Previous");
        let candidate_badge = badge_word_of(is_shipped, "Candidate");

        div()
            .look(
                Look::new()
                    .grid()
                    .grid_cols(1)
                    .gap_3()
                    .at_container(px(448.0), |look| look.grid_cols(2)),
            )
            .child(
                VersionCard::new(PRODUCTION)
                    .rate(Some(production_rate()))
                    .badge_word(production_badge)
                    .is_live(is_production_live)
                    .child(
                        div()
                            .look(Look::new().text_color(theme().muted_foreground))
                            .child(
                                Swap::new()
                                    .swap_key(production_note)
                                    .content(move || production_note),
                            ),
                    ),
            )
            .child(
                VersionCard::new(CANDIDATE)
                    .rate(candidate_rate)
                    .badge_word(candidate_badge)
                    .is_live(is_shipped)
                    .child(div().look(own_candidate_look).child(
                        Swap::new().swap_key(candidate_key).content(move || {
                            div()
                                .look(Look::new().flex().items_center().gap_1p5())
                                .child(trend_glyph_of(candidate_note.trend))
                                .child(candidate_note.text.clone())
                        }),
                    )),
            )
    }
}
